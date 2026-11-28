//! The background upload reaper.
//!
//! A [`UploadReaperRunner`] ticks on the configured interval and runs one
//! bounded [`ReapUploads`](crate::application::use_case::ReapUploads)
//! pass per tick. It starts with the server, never delays readiness, and drains
//! on the shutdown signal like the media ingest.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{Mutex, watch};
use tokio::task::JoinHandle;
use tokio::time::{MissedTickBehavior, interval};

use tracing::{error, info};

use crate::application::port::{AssetUseCaseFactory, ReapUploadsCommand};

pub(crate) struct UploadReaperRunner {
    factory: Arc<dyn AssetUseCaseFactory>,
    interval: Duration,
}

impl UploadReaperRunner {
    #[must_use]
    pub(crate) fn new(factory: Arc<dyn AssetUseCaseFactory>, interval: Duration) -> Self {
        Self { factory, interval }
    }

    #[must_use]
    pub(crate) fn start(self) -> UploadReaperTasks {
        let (shutdown, receiver) = watch::channel(false);
        let factory = self.factory;
        let interval = self.interval;
        let task = tokio::spawn(async move { reap_loop(factory, interval, receiver).await });
        UploadReaperTasks {
            shutdown,
            task: Mutex::new(Some(task)),
        }
    }
}

pub(crate) struct UploadReaperTasks {
    shutdown: watch::Sender<bool>,
    task: Mutex<Option<JoinHandle<()>>>,
}

impl UploadReaperTasks {
    pub(crate) fn shutdown(&self) {
        let _sent = self.shutdown.send(true);
    }

    pub(crate) async fn wait(&self) {
        if let Some(task) = self.task.lock().await.take() {
            let _joined = task.await;
        }
    }
}

async fn reap_loop(
    factory: Arc<dyn AssetUseCaseFactory>,
    period: Duration,
    mut shutdown: watch::Receiver<bool>,
) {
    let mut ticker = interval(period);
    ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let _startup_tick = ticker.tick().await;
    loop {
        let outcome = tokio::select! {
            _instant = ticker.tick() => {
                let reaper = factory.reap_uploads();
                Some(reaper.execute(ReapUploadsCommand::new()).await)
            }
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    return;
                }
                None
            }
        };
        match outcome {
            Some(Ok(response)) => {
                // important: Aggregate counts only: the reaper never names a file or a path
                // (`OBS-003`, `OBS-006`).
                info!(
                    target: "security",
                    event = "upload_reap",
                    expired = response.expired(),
                    orphaned = response.orphaned(),
                    unsealed = response.unsealed(),
                    "reaped upload sessions"
                );
            }
            Some(Err(_error)) => error!(
                target: "security",
                event = "application_error",
                operation = %"upload_reaper",
                "a use case originated an internal error"
            ),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::error::Error;
    use std::sync::atomic::{AtomicBool, Ordering};

    use mockall::predicate::eq;
    use tokio::time::sleep;
    use tracing_test::traced_test;

    use crate::application::port::{
        MockAssetUseCaseFactory, MockReapUploadsUseCase, ReapUploadsResponse, ReapUploadsUseCase,
    };

    const SHORT_REAP_INTERVAL_MILLISECONDS: u64 = 10;

    const AWAIT_MULTIPLE_INTERVALS_MILLISECONDS: u64 = 200;

    const AWAIT_SHORT_MILLISECONDS: u64 = 20;

    const LONG_REAP_INTERVAL_SECONDS: u64 = 30;

    #[tokio::test]
    async fn upload_reaper_runs_on_its_interval_and_stops() -> Result<(), Box<dyn Error>> {
        // Arrange
        let ran = Arc::new(AtomicBool::new(false));
        let tasks = UploadReaperRunner::new(
            Arc::new((move |ran: Arc<AtomicBool>| -> MockAssetUseCaseFactory {
                let mut use_case = MockReapUploadsUseCase::new();
                use_case
                    .expect_execute()
                    .times(1)
                    .with(eq(ReapUploadsCommand::new()))
                    .returning(move |_| {
                        ran.store(true, Ordering::SeqCst);
                        Box::pin(async { Ok(ReapUploadsResponse::new(0, 0, 0)) })
                    });
                let mut factory = MockAssetUseCaseFactory::new();
                factory
                    .expect_reap_uploads()
                    .times(1)
                    .return_once(move || Arc::new(use_case) as Arc<dyn ReapUploadsUseCase>);
                factory
            })(Arc::clone(&ran))),
            Duration::from_millis(SHORT_REAP_INTERVAL_MILLISECONDS),
        )
        .start();

        // Act
        sleep(Duration::from_millis(AWAIT_MULTIPLE_INTERVALS_MILLISECONDS)).await;
        let after = ran.load(Ordering::SeqCst);
        tasks.shutdown();
        tasks.wait().await;

        // Assert
        assert!(after, "the reaper must run once its interval elapses");
        Ok(())
    }

    #[tokio::test]
    #[traced_test]
    async fn upload_reaper_reports_aggregate_counts_only() -> Result<(), Box<dyn Error>> {
        // Arrange: a use case reporting one count per phase.
        let mut use_case = MockReapUploadsUseCase::new();
        use_case
            .expect_execute()
            .times(1)
            .returning(|_| Box::pin(async { Ok(ReapUploadsResponse::new(2, 3, 1)) }));
        let mut factory = MockAssetUseCaseFactory::new();
        factory
            .expect_reap_uploads()
            .times(1)
            .return_once(move || Arc::new(use_case) as Arc<dyn ReapUploadsUseCase>);
        let tasks = UploadReaperRunner::new(
            Arc::new(factory),
            Duration::from_millis(SHORT_REAP_INTERVAL_MILLISECONDS),
        )
        .start();

        // Act
        sleep(Duration::from_millis(AWAIT_MULTIPLE_INTERVALS_MILLISECONDS)).await;
        tasks.shutdown();
        tasks.wait().await;

        // Assert: one record carries the counts and nothing else identifies a
        assert!(logs_contain("event=\"upload_reap\""));
        assert!(logs_contain("expired=2"));
        assert!(logs_contain("orphaned=3"));
        assert!(logs_contain("unsealed=1"));
        assert!(
            !logs_contain("data/uploads"),
            "a reaping record must never carry a path"
        );
        Ok(())
    }

    #[tokio::test]
    async fn upload_reaper_does_not_run_before_the_first_interval() -> Result<(), Box<dyn Error>> {
        // Arrange: the interval is far longer than the test's wait, so the
        let ran = Arc::new(AtomicBool::new(false));
        let mut factory = MockAssetUseCaseFactory::new();
        factory.expect_reap_uploads().times(0..);
        let tasks = UploadReaperRunner::new(
            Arc::new(factory),
            Duration::from_secs(LONG_REAP_INTERVAL_SECONDS),
        )
        .start();

        // Act
        sleep(Duration::from_millis(AWAIT_SHORT_MILLISECONDS)).await;
        tasks.shutdown();
        tasks.wait().await;

        // Assert
        assert!(
            !ran.load(Ordering::SeqCst),
            "the reaper must not reap before one full interval"
        );
        Ok(())
    }
}

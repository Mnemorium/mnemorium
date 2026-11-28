//! The logging subscriber, its sinks and the security-event format.

use std::io::stdout;

use anyhow::Context as _;
use tracing::info;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation as FileRotation};
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::util::SubscriberInitExt as _;
use tracing_subscriber::{EnvFilter, fmt};

use crate::domain::model::{Logging, Rotation};

const LOG_DIRECTORY: &str = "logs";
const LOG_FILE_NAME: &str = "mnemorium.log";
const SECURITY_FLOOR: &str = "security=debug";

pub(crate) fn setup(logging: &Logging) -> anyhow::Result<WorkerGuard> {
    let with_floor = format!("{},{SECURITY_FLOOR}", logging.level().trim());
    let filter = EnvFilter::try_new(with_floor).context("invalid logging level directives")?;

    let rotation = match logging.rotation() {
        Rotation::Minutely => FileRotation::MINUTELY,
        Rotation::Hourly => FileRotation::HOURLY,
        Rotation::Daily => FileRotation::DAILY,
        Rotation::Never => FileRotation::NEVER,
    };

    let appender = RollingFileAppender::builder()
        .rotation(rotation)
        .filename_prefix(LOG_FILE_NAME)
        .max_log_files(usize::try_from(logging.max_files()).unwrap_or(usize::MAX))
        .build(LOG_DIRECTORY)
        .context("failed to create the log file appender")?;

    let (non_blocking, guard) = tracing_appender::non_blocking(appender);

    let file_layer = fmt::layer().with_writer(non_blocking).with_ansi(false);
    let stdout_layer = fmt::layer().with_writer(stdout).with_ansi(logging.ansi());

    tracing_subscriber::registry()
        .with(filter)
        .with(file_layer)
        .with(stdout_layer)
        .init();

    info!(
        target: "security",
        event = "lifecycle",
        component = "logging",
        outcome = "initialized",
        "logging initialized"
    );

    Ok(guard)
}

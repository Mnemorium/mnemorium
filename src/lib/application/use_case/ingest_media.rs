//! The `IngestMedia` use case.

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::path::{Component, Path};
use std::pin::Pin;
use std::sync::Arc;

use chrono::Utc;

use tracing::info;

use crate::application::port::{
    IngestMediaCommand, IngestMediaError, IngestMediaResponse, IngestMediaUseCase, IngestRequest,
};
use crate::application::use_case::media_path;
use crate::domain::NumericID;
use crate::domain::model::{
    Audio, File, GalleryItemMedia, Image, ProbedAudio, ProbedImage, ProbedVideo, ResourceKind,
    Video, Visibility,
};
use crate::domain::port::{
    AssetUnitOfWork, AudioFilter, AudioRepository as _, ContentTypeSniffer, EpisodeFilter,
    FileFilter, FileRepository as _, GalleryItemFilter, GalleryRepository as _, IdentityUnitOfWork,
    ImageFilter, ImageRepository as _, LibraryUnitOfWork, MediaEntry, MediaProbe, MediaSource,
    MimeTypeFilter, MimeTypeRepository as _, MovieFilter, MovieRepository as _,
    MusicAlbumRepository as _, MusicRecordingFilter, NewResource, RepositoryError,
    ResourceRepository as _, SeriesRepository as _, UnitOfWork, UnitOfWorkFactory, UserFilter,
    UserRepository as _, UserUnitOfWork, VideoFilter, VideoRepository as _,
};

const ROOT_ADMIN_USER_ID: NumericID = 0;

enum Verdict {
    Changed,
    Completed,
    Missing,
    Registered,
    Removed,
    Skipped,
    Untouched,
}

#[derive(Default)]
struct Counts {
    changed: u64,
    completed: u64,
    missing: u64,
    registered: u64,
    removed: u64,
    skipped: u64,
    untouched: u64,
}

impl Counts {
    fn finish(self) -> IngestMediaResponse {
        IngestMediaResponse::new(
            self.registered,
            self.completed,
            self.untouched,
            self.changed,
            self.missing,
            self.removed,
            self.skipped,
        )
    }

    fn record(&mut self, verdict: &Verdict) {
        let counter = match *verdict {
            Verdict::Registered => &mut self.registered,
            Verdict::Completed => &mut self.completed,
            Verdict::Untouched => &mut self.untouched,
            Verdict::Changed => &mut self.changed,
            Verdict::Missing => &mut self.missing,
            Verdict::Removed => &mut self.removed,
            Verdict::Skipped => &mut self.skipped,
        };
        *counter = counter.saturating_add(1);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MediaKind {
    Audio,
    Image,
    Video,
}

enum MediaRow {
    Audio(ProbedAudio),
    Image(ProbedImage),
    Video(ProbedVideo),
}

pub(crate) struct IngestMedia<F, N, P, S> {
    media_probe: Arc<P>,
    media_source: Arc<S>,
    sniffer: Arc<N>,
    unit_of_work_factory: Arc<F>,
}

impl<F, N, P, S> IngestMedia<F, N, P, S>
where
    F: UnitOfWorkFactory,
    F::Uow: AssetUnitOfWork + IdentityUnitOfWork + LibraryUnitOfWork + UserUnitOfWork,
    N: ContentTypeSniffer,
    P: MediaProbe,
    S: MediaSource,
{
    async fn backfill(&self, file: File, media: MediaRow) -> Result<Verdict, IngestMediaError> {
        let mut unit_of_work = self.begin_write().await?;
        match self.insert_media_row(&mut unit_of_work, &file, media).await {
            Ok(()) => {
                unit_of_work
                    .commit()
                    .await
                    .map_err(|error| IngestMediaError::Unknown(error.into()))?;
                Ok(Verdict::Completed)
            }
            Err(IngestMediaError::Unknown(error))
                if error.chain().any(|cause| {
                    matches!(
                        cause.downcast_ref::<RepositoryError>(),
                        Some(RepositoryError::AlreadyExist)
                    )
                }) =>
            {
                discard(unit_of_work).await;
                Ok(Verdict::Untouched)
            }
            // important: A media row the datastore rejects is unrepresentable rather than
            // fatal: one skipped file must never stop the scan.
            Err(IngestMediaError::Unknown(error))
                if error.chain().any(|cause| {
                    matches!(
                        cause.downcast_ref::<RepositoryError>(),
                        Some(RepositoryError::DataIntegrityViolation)
                    )
                }) =>
            {
                discard(unit_of_work).await;
                Ok(Verdict::Skipped)
            }
            Err(error) => {
                discard(unit_of_work).await;
                Err(error)
            }
        }
    }

    async fn begin_read(&self) -> Result<F::Uow, IngestMediaError> {
        self.unit_of_work_factory
            .begin()
            .await
            .map_err(|error| IngestMediaError::Unknown(error.into()))
    }

    async fn begin_write(&self) -> Result<F::Uow, IngestMediaError> {
        self.unit_of_work_factory
            .begin_write()
            .await
            .map_err(|error| IngestMediaError::Unknown(error.into()))
    }

    async fn find(&self, path: &str) -> Result<Option<File>, IngestMediaError> {
        let mut unit_of_work = self.begin_read().await?;
        let found = unit_of_work
            .files()
            .search(&FileFilter {
                path: Some(path.to_owned()),
                ..FileFilter::default()
            })
            .await
            .map_err(|error| IngestMediaError::Unknown(error.into()))?
            .into_iter()
            .next();
        discard(unit_of_work).await;
        Ok(found)
    }

    async fn handle_path(
        &self,
        path: &str,
        supported: &HashSet<String>,
    ) -> Result<Verdict, IngestMediaError> {
        match self
            .media_source
            .stat(path)
            .await
            .map_err(|error| IngestMediaError::Unknown(error.into()))?
        {
            Some(entry) => {
                self.reconcile(
                    &entry,
                    self.find(&entry.relative_path).await?.as_ref(),
                    supported,
                )
                .await
            }
            None => self.remove_file(path).await,
        }
    }

    async fn insert_media_row<U>(
        &self,
        unit_of_work: &mut U,
        file: &File,
        media: MediaRow,
    ) -> Result<(), IngestMediaError>
    where
        U: LibraryUnitOfWork,
    {
        let name = Path::new(file.path()).file_name().map_or_else(
            || file.path().to_owned(),
            |name| name.to_string_lossy().into_owned(),
        );
        match media {
            MediaRow::Image(probed) => {
                let pending =
                    Image::from_probed(0, name, probed, Utc::now().date_naive(), file.id(), None);
                unit_of_work
                    .images()
                    .create(pending)
                    .await
                    .map(|_created| ())
                    .map_err(|error| IngestMediaError::Unknown(error.into()))
            }
            MediaRow::Video(probed) => {
                let pending = Video::from_probed(0, probed, file.id(), None);
                unit_of_work
                    .videos()
                    .create(pending)
                    .await
                    .map(|_created| ())
                    .map_err(|error| IngestMediaError::Unknown(error.into()))
            }
            MediaRow::Audio(probed) => {
                let pending = Audio::from_probed(0, name, probed, file.id());
                unit_of_work
                    .audios()
                    .create(pending)
                    .await
                    .map(|_created| ())
                    .map_err(|error| IngestMediaError::Unknown(error.into()))
            }
        }
    }

    async fn load_snapshot(
        &self,
    ) -> Result<(HashMap<String, File>, HashSet<String>), IngestMediaError> {
        let mut unit_of_work = self.begin_read().await?;
        let files = unit_of_work
            .files()
            .search(&FileFilter::default())
            .await
            .map_err(|error| IngestMediaError::Unknown(error.into()))?;
        let supported = unit_of_work
            .mime_types()
            .search(&MimeTypeFilter::default())
            .await
            .map_err(|error| IngestMediaError::Unknown(error.into()))?;
        discard(unit_of_work).await;
        Ok((
            files
                .into_iter()
                .map(|file| (file.path().to_owned(), file))
                .collect(),
            supported
                .into_iter()
                .map(|mime_type| mime_type.mime_type_id().to_owned())
                .collect(),
        ))
    }

    async fn load_supported_mime_types(&self) -> Result<HashSet<String>, IngestMediaError> {
        let mut unit_of_work = self.begin_read().await?;
        let supported = unit_of_work
            .mime_types()
            .search(&MimeTypeFilter::default())
            .await
            .map_err(|error| IngestMediaError::Unknown(error.into()))?;
        discard(unit_of_work).await;
        Ok(supported
            .into_iter()
            .map(|mime_type| mime_type.mime_type_id().to_owned())
            .collect())
    }

    async fn media_row_exists(
        &self,
        file: &File,
        kind: MediaKind,
    ) -> Result<bool, IngestMediaError> {
        let mut unit_of_work = self.begin_read().await?;
        let exists = match kind {
            MediaKind::Image => !unit_of_work
                .images()
                .search(&ImageFilter {
                    file_id: Some(file.id()),
                    ..ImageFilter::default()
                })
                .await
                .map_err(|error| IngestMediaError::Unknown(error.into()))?
                .is_empty(),
            MediaKind::Video => !unit_of_work
                .videos()
                .search(&VideoFilter {
                    file_id: Some(file.id()),
                    ..VideoFilter::default()
                })
                .await
                .map_err(|error| IngestMediaError::Unknown(error.into()))?
                .is_empty(),
            MediaKind::Audio => !unit_of_work
                .audios()
                .search(&AudioFilter {
                    file_id: Some(file.id()),
                    ..AudioFilter::default()
                })
                .await
                .map_err(|error| IngestMediaError::Unknown(error.into()))?
                .is_empty(),
        };
        discard(unit_of_work).await;
        Ok(exists)
    }

    #[must_use]
    pub(crate) fn new(
        unit_of_work_factory: Arc<F>,
        media_source: Arc<S>,
        sniffer: Arc<N>,
        media_probe: Arc<P>,
    ) -> Self {
        Self {
            media_probe,
            media_source,
            sniffer,
            unit_of_work_factory,
        }
    }

    async fn probe(&self, kind: MediaKind, relative: &str) -> Option<MediaRow> {
        let path = media_path(relative);
        match kind {
            MediaKind::Image => self
                .media_probe
                .image(&path)
                .await
                .ok()
                .flatten()
                .map(MediaRow::Image),
            MediaKind::Video => self
                .media_probe
                .video(&path)
                .await
                .ok()
                .flatten()
                .map(MediaRow::Video),
            MediaKind::Audio => self
                .media_probe
                .audio(&path)
                .await
                .ok()
                .flatten()
                .map(MediaRow::Audio),
        }
    }

    async fn reconcile(
        &self,
        entry: &MediaEntry,
        registered: Option<&File>,
        supported: &HashSet<String>,
    ) -> Result<Verdict, IngestMediaError> {
        let Some(file) = registered else {
            return self.register(entry, supported).await;
        };

        if file.size_bytes() != entry.size_bytes || file.modified_at() != entry.modified_at {
            return Ok(Verdict::Changed);
        }

        let Some(kind) = media_kind(file.mime_type_id()) else {
            return Ok(Verdict::Untouched);
        };
        if self.media_row_exists(file, kind).await? {
            return Ok(Verdict::Untouched);
        }

        let Some(media) = self.probe(kind, file.path()).await else {
            return Ok(Verdict::Skipped);
        };
        self.backfill(file.clone(), media).await
    }

    async fn register(
        &self,
        entry: &MediaEntry,
        supported: &HashSet<String>,
    ) -> Result<Verdict, IngestMediaError> {
        let absolute = media_path(&entry.relative_path);
        let Ok(Some(mime_type_id)) = self.sniffer.sniff(&absolute).await else {
            return Ok(Verdict::Skipped);
        };
        let Some(kind) = media_kind(&mime_type_id) else {
            return Ok(Verdict::Skipped);
        };
        // important: The caller owns the accept-list. `infer` reports any type it
        // recognises; the datastore's `mime_type` table is the supported set,
        // so an unseeded type is skipped as unsupported rather than attempted
        // and rejected by the foreign key.
        if !supported.contains(&mime_type_id) {
            return Ok(Verdict::Skipped);
        }
        let Some(media) = self.probe(kind, &entry.relative_path).await else {
            return Ok(Verdict::Skipped);
        };

        let mut unit_of_work = self.begin_write().await?;
        let Some(root_admin) = unit_of_work
            .users()
            .search(&UserFilter {
                id: Some(ROOT_ADMIN_USER_ID),
                ..UserFilter::default()
            })
            .await
            .map_err(|error| IngestMediaError::Unknown(error.into()))?
            .into_iter()
            .next()
        else {
            discard(unit_of_work).await;
            return Ok(Verdict::Skipped);
        };

        let pending = File::try_new(
            0,
            entry.relative_path.clone(),
            root_admin.id(),
            false,
            mime_type_id,
            Utc::now().date_naive(),
            entry.size_bytes,
            entry.modified_at,
            None,
            None,
        )
        .map_err(|error| IngestMediaError::Unknown(anyhow::Error::new(error)))?;

        let created = unit_of_work.files().create(pending).await;
        let file = match created {
            Ok(file) => file,
            // important: A concurrent driver registered the path first, or the file is
            // unrepresentable: either way this one file is skipped rather than
            // aborting the scan.
            Err(RepositoryError::AlreadyExist | RepositoryError::DataIntegrityViolation) => {
                discard(unit_of_work).await;
                return Ok(Verdict::Skipped);
            }
            Err(error) => {
                discard(unit_of_work).await;
                return Err(IngestMediaError::Unknown(error.into()));
            }
        };

        // important: A scanned file is a resource exactly as an uploaded one is: the scan
        // registers the `PRIVATE`, Root-Admin-owned `FILE` resource that
        // `complete_upload` writes, at the file's own identifier, so the file
        // becomes discoverable by the identifier its link promises
        // (`REQ-AUTHORIZATION-025`). A concurrent driver's row is tolerated.
        let resource = unit_of_work
            .resources()
            .create(NewResource {
                auth_parent: None,
                entity_id: file.id(),
                kind: ResourceKind::File,
                owner_id: Some(root_admin.id()),
                visibility: Visibility::Private,
            })
            .await;
        match resource {
            Ok(_) | Err(RepositoryError::AlreadyExist) => {}
            Err(error) => {
                discard(unit_of_work).await;
                return Err(IngestMediaError::Unknown(error.into()));
            }
        }

        match self.insert_media_row(&mut unit_of_work, &file, media).await {
            Ok(()) => {
                unit_of_work
                    .commit()
                    .await
                    .map_err(|error| IngestMediaError::Unknown(error.into()))?;
                Ok(Verdict::Registered)
            }
            Err(IngestMediaError::Unknown(error))
                if error.chain().any(|cause| {
                    matches!(
                        cause.downcast_ref::<RepositoryError>(),
                        Some(RepositoryError::DataIntegrityViolation)
                    )
                }) =>
            {
                discard(unit_of_work).await;
                Ok(Verdict::Skipped)
            }
            Err(error) => {
                discard(unit_of_work).await;
                Err(error)
            }
        }
    }

    async fn remove_file(&self, path: &str) -> Result<Verdict, IngestMediaError> {
        let Some(file) = self.find(path).await? else {
            return Ok(Verdict::Skipped);
        };
        Ok(self
            .remove_registered(&file)
            .await
            .unwrap_or(Verdict::Missing))
    }

    async fn remove_registered(&self, file: &File) -> Result<Verdict, IngestMediaError> {
        let mut unit_of_work = self.begin_write().await?;
        let cascade = async {
            let image_row = unit_of_work
                .images()
                .search(&ImageFilter {
                    file_id: Some(file.id()),
                    ..ImageFilter::default()
                })
                .await?
                .into_iter()
                .next();
            if let Some(image) = image_row {
                unit_of_work
                    .galleries()
                    .delete_item(&GalleryItemFilter {
                        media: Some(GalleryItemMedia::Image(image.id())),
                        ..GalleryItemFilter::default()
                    })
                    .await?;
                let _deleted = unit_of_work
                    .images()
                    .delete(&ImageFilter {
                        id: Some(image.id()),
                        ..ImageFilter::default()
                    })
                    .await?;
            }

            let video_row = unit_of_work
                .videos()
                .search(&VideoFilter {
                    file_id: Some(file.id()),
                    ..VideoFilter::default()
                })
                .await?
                .into_iter()
                .next();
            if let Some(video) = video_row {
                let movie_row = unit_of_work
                    .movies()
                    .search(&MovieFilter {
                        video_id: Some(video.id()),
                        ..MovieFilter::default()
                    })
                    .await?;
                if let Some(movie) = movie_row.into_iter().next() {
                    let _movie_removed = unit_of_work
                        .movies()
                        .delete(&MovieFilter {
                            id: Some(movie.id()),
                            ..MovieFilter::default()
                        })
                        .await?;
                }
                let _episode_removed = unit_of_work
                    .series()
                    .delete_episode(&EpisodeFilter {
                        video_id: Some(video.id()),
                        ..EpisodeFilter::default()
                    })
                    .await?;
                unit_of_work
                    .galleries()
                    .delete_item(&GalleryItemFilter {
                        media: Some(GalleryItemMedia::Video(video.id())),
                        ..GalleryItemFilter::default()
                    })
                    .await?;
                let _video_removed = unit_of_work
                    .videos()
                    .delete(&VideoFilter {
                        id: Some(video.id()),
                        ..VideoFilter::default()
                    })
                    .await?;
            }

            let audio_row = unit_of_work
                .audios()
                .search(&AudioFilter {
                    file_id: Some(file.id()),
                    ..AudioFilter::default()
                })
                .await?
                .into_iter()
                .next();
            if let Some(audio) = audio_row {
                let _recording_removed = unit_of_work
                    .music_albums()
                    .delete_recording(&MusicRecordingFilter {
                        audio_id: Some(audio.id()),
                        ..MusicRecordingFilter::default()
                    })
                    .await?;
                let _audio_removed = unit_of_work
                    .audios()
                    .delete(&AudioFilter {
                        id: Some(audio.id()),
                        ..AudioFilter::default()
                    })
                    .await?;
            }

            let _file_removed = unit_of_work
                .files()
                .delete(&FileFilter {
                    id: Some(file.id()),
                    ..FileFilter::default()
                })
                .await?;
            Ok::<(), RepositoryError>(())
        }
        .await;
        if cascade.is_err() {
            discard(unit_of_work).await;
            return Ok(Verdict::Missing);
        }
        unit_of_work
            .commit()
            .await
            .map_err(|error| IngestMediaError::Unknown(error.into()))?;
        Ok(Verdict::Removed)
    }

    async fn rename(&self, from: &str, to: &str) -> Result<Verdict, IngestMediaError> {
        let Some(file) = self.find(from).await? else {
            let supported = self.load_supported_mime_types().await?;
            return self.handle_path(to, &supported).await;
        };
        let path = Path::new(to);
        if path.as_os_str().is_empty()
            || !path
                .components()
                .all(|component| matches!(component, Component::Normal(_)))
        {
            return Ok(Verdict::Skipped);
        }

        let mut unit_of_work = self.begin_write().await?;
        let mut renamed = file;
        if let Err(error) = renamed.set_path(to.to_owned()) {
            discard(unit_of_work).await;
            return Err(IngestMediaError::Unknown(anyhow::Error::new(error)));
        }
        let saved = unit_of_work.files().save(renamed).await;
        match saved {
            Ok(_saved) => {
                unit_of_work
                    .commit()
                    .await
                    .map_err(|error| IngestMediaError::Unknown(error.into()))?;
                Ok(Verdict::Untouched)
            }
            Err(RepositoryError::AlreadyExist) => {
                discard(unit_of_work).await;
                Ok(Verdict::Skipped)
            }
            Err(error) => {
                discard(unit_of_work).await;
                Err(IngestMediaError::Unknown(error.into()))
            }
        }
    }
}

impl<F, N, P, S> IngestMediaUseCase for IngestMedia<F, N, P, S>
where
    F: UnitOfWorkFactory,
    F::Uow: AssetUnitOfWork + IdentityUnitOfWork + LibraryUnitOfWork + UserUnitOfWork,
    N: ContentTypeSniffer,
    P: MediaProbe,
    S: MediaSource,
{
    fn execute<'future>(
        &'future self,
        command: IngestMediaCommand,
    ) -> Pin<Box<dyn Future<Output = Result<IngestMediaResponse, IngestMediaError>> + Send + 'future>>
    {
        Box::pin(async move {
            let mut counts = Counts::default();
            let request = command.request().clone();
            match request {
                IngestRequest::Scan => {
                    // important: An absent root walks nothing: the library is reconciled
                    // as empty, so every registered file is removed. The runner
                    // first waits the configured window for the mount.
                    let entries = self
                        .media_source
                        .walk()
                        .await
                        .map_err(|error| IngestMediaError::Unknown(error.into()))?
                        .unwrap_or_default();
                    let (registered, supported) = self.load_snapshot().await?;
                    let mut walked = HashSet::new();
                    for entry in &entries {
                        walked.insert(entry.relative_path.clone());
                        counts.record(
                            &self
                                .reconcile(entry, registered.get(&entry.relative_path), &supported)
                                .await?,
                        );
                    }
                    for (path, file) in &registered {
                        if !walked.contains(path) {
                            let verdict = self
                                .remove_registered(file)
                                .await
                                .unwrap_or(Verdict::Missing);
                            counts.record(&verdict);
                        }
                    }
                }
                IngestRequest::Path(path) => {
                    let supported = self.load_supported_mime_types().await?;
                    counts.record(&self.handle_path(&path, &supported).await?);
                }
                IngestRequest::Rename { from, to } => {
                    counts.record(&self.rename(&from, &to).await?);
                }
                IngestRequest::Remove(path) => {
                    counts.record(&self.remove_file(&path).await?);
                }
            }
            let report = counts.finish();
            info!(
                target: "security",
                event = "ingest",
                registered = report.registered(),
                completed = report.completed(),
                untouched = report.untouched(),
                changed = report.changed(),
                missing = report.missing(),
                removed = report.removed(),
                skipped = report.skipped(),
                "reconciled the library root"
            );
            Ok(report)
        })
    }
}

async fn discard<U>(unit_of_work: U)
where
    U: UnitOfWork,
{
    let _rollback = unit_of_work.rollback().await;
}

fn media_kind(mime_type_id: &str) -> Option<MediaKind> {
    if mime_type_id.starts_with("image/") {
        Some(MediaKind::Image)
    } else if mime_type_id.starts_with("video/") {
        Some(MediaKind::Video)
    } else if mime_type_id.starts_with("audio/") {
        Some(MediaKind::Audio)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::{
        AudioError, FileError, MimeType, Orientation, Origin, Resource, ResourceKind, Role,
        ScanType, User, Visibility,
    };
    use rstest::fixture;

    use crate::domain::port::{
        ContentTypeSnifferError, MediaProbeError, MockContentTypeSniffer, MockImageRepository,
        MockMediaProbe, MockMediaSource, MockResourceRepository,
    };

    use crate::test_helpers::*;
    use chrono::{NaiveDate, NaiveDateTime};
    use std::error::Error;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};
    use tracing_test::traced_test;

    type UseCase =
        IngestMedia<TestFactory, MockContentTypeSniffer, MockMediaProbe, MockMediaSource>;

    #[fixture]
    fn instant() -> NaiveDateTime {
        NaiveDateTime::parse_from_str("2026-10-28 10:00:00", "%Y-%m-%d %H:%M:%S")
            .unwrap_or_default()
    }

    fn entry(path: &str, size_bytes: i64) -> MediaEntry {
        MediaEntry {
            modified_at: instant(),
            relative_path: path.to_owned(),
            size_bytes,
        }
    }

    fn registered_file(
        path: &str,
        mime_type_id: &str,
        size_bytes: i64,
    ) -> Result<File, Box<dyn Error>> {
        Ok(File::try_new(
            7,
            path.to_owned(),
            0,
            false,
            mime_type_id.to_owned(),
            NaiveDate::from_ymd_opt(2026, 10, 28).unwrap_or_default(),
            size_bytes,
            instant(),
            None,
            None,
        )?)
    }

    #[fixture]
    fn supported_mime_types() -> Vec<MimeType> {
        ["audio/mpeg", "image/png", "video/mp4"]
            .into_iter()
            .filter_map(|mime_type_id| MimeType::try_new(mime_type_id.to_owned()).ok())
            .collect()
    }

    fn factory(unit_of_works: Vec<TestUow>) -> Arc<TestFactory> {
        Arc::new(TestFactory {
            unit_of_works: Mutex::new(unit_of_works),
        })
    }

    fn use_case(
        factory: Arc<TestFactory>,
        source: MockMediaSource,
        sniffer: MockContentTypeSniffer,
        probe: MockMediaProbe,
    ) -> UseCase {
        IngestMedia::new(
            factory,
            Arc::new(source),
            Arc::new(sniffer),
            Arc::new(probe),
        )
    }

    fn fixture_mime_type(path: &Path) -> &'static str {
        if path.to_string_lossy().ends_with("track.flac") {
            "audio/x-flac"
        } else {
            "image/png"
        }
    }

    fn sniff_fixture(path: &Path) -> Result<Option<String>, ContentTypeSnifferError> {
        if path.to_string_lossy().ends_with("secret.png") {
            return Err(ContentTypeSnifferError::Unknown(anyhow::anyhow!(
                "the content could not be read"
            )));
        }
        Ok(Some("image/png".to_owned()))
    }

    #[tokio::test]
    async fn scan_registers_an_image_with_its_file_and_media_row() -> Result<(), Box<dyn Error>> {
        // Arrange
        let (mut storing, committed) =
            (move |path: &'static str,
                   mime_type_id: &'static str,
                   size_bytes: i64,
                   resource_exists: bool|
                  -> Result<(TestUow, Arc<AtomicBool>), Box<dyn Error>> {
                let root = User::try_new(0, "root".to_owned(), None, 0, Role::Admin)?;
                let mut uow = TestUow::default();
                uow.users.expect_search().times(1).returning(move |_| {
                    let found = root.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
                uow.files
                    .expect_create()
                    .times(1)
                    .withf(move |file| {
                        file.origin() == Origin::Scanned
                            && file.user_id() == 0
                            && file.size_bytes() == size_bytes
                            && file.modified_at() == instant()
                            && file.mime_type_id() == mime_type_id
                            && file.integrity_hash().is_none()
                    })
                    .returning(move |_| {
                        let stored = registered_file(path, mime_type_id, size_bytes)
                            .map_err(|_| RepositoryError::OperationFailed);
                        Box::pin(async move { stored })
                    });
                (move |unit_of_work: &mut TestUow, already_exists: bool| {
                    let mut resources = MockResourceRepository::new();
                    resources
                        .expect_create()
                        .times(1)
                        .withf(|resource| {
                            resource.kind == ResourceKind::File
                                && resource.entity_id == 7
                                && resource.owner_id == Some(0)
                                && resource.visibility == Visibility::Private
                                && resource.auth_parent.is_none()
                        })
                        .return_once(move |resource| {
                            let stored = if already_exists {
                                Err(RepositoryError::AlreadyExist)
                            } else {
                                Ok(Resource::from_stored(
                                    1,
                                    resource.kind,
                                    resource.entity_id,
                                    resource.owner_id,
                                    None,
                                    resource.visibility,
                                ))
                            };
                            Box::pin(async move { stored })
                        });
                    unit_of_work.resources = resources;
                })(&mut uow, resource_exists);
                let committed = Arc::clone(&uow.committed);
                Ok((uow, committed))
            })("photo.png", "image/png", 3, false)?;
        storing
            .images
            .expect_create()
            .times(1)
            .withf(|image: &Image| {
                image.width_px() == 640 && image.height_px() == 480 && image.name() == "photo.png"
            })
            .returning(|image| Box::pin(async move { Ok(image) }));
        let mut source = MockMediaSource::new();
        (move |source: &mut MockMediaSource, entries: Vec<MediaEntry>| {
            source.expect_walk().times(1).returning(move || {
                let found = entries.clone();
                Box::pin(async move { Ok(Some(found)) })
            });
        })(&mut source, vec![entry("photo.png", 3)]);
        let mut sniffer = MockContentTypeSniffer::new();
        (move |sniffer: &mut MockContentTypeSniffer, mime_type_id: &'static str| {
            sniffer
                .expect_sniff()
                .times(1)
                .returning(move |_| Box::pin(async move { Ok(Some(mime_type_id.to_owned())) }));
        })(&mut sniffer, "image/png");
        let mut probe = MockMediaProbe::new();
        probe
            .expect_image()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Some(probed_image())) }));
        let use_case = use_case(
            factory(vec![
                (move |files: Vec<File>| -> TestUow {
                    let mut uow = (move |files: Vec<File>| -> TestUow {
                        let mut uow = TestUow::default();
                        uow.files.expect_search().times(1).returning(move |_| {
                            let found = files.clone();
                            Box::pin(async move { Ok(found) })
                        });
                        uow
                    })(files);
                    uow.mime_types
                        .expect_search()
                        .times(1)
                        .returning(|_| Box::pin(async { Ok(supported_mime_types()) }));
                    uow
                })(Vec::new()),
                storing,
            ]),
            source,
            sniffer,
            probe,
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Scan))
            .await?;

        // Assert: the stored file is attributed to the Root Admin, marked as
        assert_eq!(report.registered(), 1);
        assert!(committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn scan_registers_a_video_with_its_media_row() -> Result<(), Box<dyn Error>> {
        // Arrange
        let (mut storing, committed) =
            (move |path: &'static str,
                   mime_type_id: &'static str,
                   size_bytes: i64,
                   resource_exists: bool|
                  -> Result<(TestUow, Arc<AtomicBool>), Box<dyn Error>> {
                let root = User::try_new(0, "root".to_owned(), None, 0, Role::Admin)?;
                let mut uow = TestUow::default();
                uow.users.expect_search().times(1).returning(move |_| {
                    let found = root.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
                uow.files
                    .expect_create()
                    .times(1)
                    .withf(move |file| {
                        file.origin() == Origin::Scanned
                            && file.user_id() == 0
                            && file.size_bytes() == size_bytes
                            && file.modified_at() == instant()
                            && file.mime_type_id() == mime_type_id
                            && file.integrity_hash().is_none()
                    })
                    .returning(move |_| {
                        let stored = registered_file(path, mime_type_id, size_bytes)
                            .map_err(|_| RepositoryError::OperationFailed);
                        Box::pin(async move { stored })
                    });
                (move |unit_of_work: &mut TestUow, already_exists: bool| {
                    let mut resources = MockResourceRepository::new();
                    resources
                        .expect_create()
                        .times(1)
                        .withf(|resource| {
                            resource.kind == ResourceKind::File
                                && resource.entity_id == 7
                                && resource.owner_id == Some(0)
                                && resource.visibility == Visibility::Private
                                && resource.auth_parent.is_none()
                        })
                        .return_once(move |resource| {
                            let stored = if already_exists {
                                Err(RepositoryError::AlreadyExist)
                            } else {
                                Ok(Resource::from_stored(
                                    1,
                                    resource.kind,
                                    resource.entity_id,
                                    resource.owner_id,
                                    None,
                                    resource.visibility,
                                ))
                            };
                            Box::pin(async move { stored })
                        });
                    unit_of_work.resources = resources;
                })(&mut uow, resource_exists);
                let committed = Arc::clone(&uow.committed);
                Ok((uow, committed))
            })("clip.mp4", "video/mp4", 4, false)?;
        storing
            .videos
            .expect_create()
            .times(1)
            .withf(|video| video.width() == 640 && video.frame_count() == 30)
            .returning(|video| Box::pin(async move { Ok(video) }));
        let mut source = MockMediaSource::new();
        (move |source: &mut MockMediaSource, entries: Vec<MediaEntry>| {
            source.expect_walk().times(1).returning(move || {
                let found = entries.clone();
                Box::pin(async move { Ok(Some(found)) })
            });
        })(&mut source, vec![entry("clip.mp4", 4)]);
        let mut sniffer = MockContentTypeSniffer::new();
        (move |sniffer: &mut MockContentTypeSniffer, mime_type_id: &'static str| {
            sniffer
                .expect_sniff()
                .times(1)
                .returning(move |_| Box::pin(async move { Ok(Some(mime_type_id.to_owned())) }));
        })(&mut sniffer, "video/mp4");
        let mut probe = MockMediaProbe::new();
        probe
            .expect_video()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Some(probed_video())) }));
        let use_case = use_case(
            factory(vec![
                (move |files: Vec<File>| -> TestUow {
                    let mut uow = (move |files: Vec<File>| -> TestUow {
                        let mut uow = TestUow::default();
                        uow.files.expect_search().times(1).returning(move |_| {
                            let found = files.clone();
                            Box::pin(async move { Ok(found) })
                        });
                        uow
                    })(files);
                    uow.mime_types
                        .expect_search()
                        .times(1)
                        .returning(|_| Box::pin(async { Ok(supported_mime_types()) }));
                    uow
                })(Vec::new()),
                storing,
            ]),
            source,
            sniffer,
            probe,
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Scan))
            .await?;

        // Assert
        assert_eq!(report.registered(), 1);
        assert!(committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn scan_registers_an_audio_file_with_absent_measurements() -> Result<(), Box<dyn Error>> {
        // Arrange
        let (mut storing, committed) =
            (move |path: &'static str,
                   mime_type_id: &'static str,
                   size_bytes: i64,
                   resource_exists: bool|
                  -> Result<(TestUow, Arc<AtomicBool>), Box<dyn Error>> {
                let root = User::try_new(0, "root".to_owned(), None, 0, Role::Admin)?;
                let mut uow = TestUow::default();
                uow.users.expect_search().times(1).returning(move |_| {
                    let found = root.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
                uow.files
                    .expect_create()
                    .times(1)
                    .withf(move |file| {
                        file.origin() == Origin::Scanned
                            && file.user_id() == 0
                            && file.size_bytes() == size_bytes
                            && file.modified_at() == instant()
                            && file.mime_type_id() == mime_type_id
                            && file.integrity_hash().is_none()
                    })
                    .returning(move |_| {
                        let stored = registered_file(path, mime_type_id, size_bytes)
                            .map_err(|_| RepositoryError::OperationFailed);
                        Box::pin(async move { stored })
                    });
                (move |unit_of_work: &mut TestUow, already_exists: bool| {
                    let mut resources = MockResourceRepository::new();
                    resources
                        .expect_create()
                        .times(1)
                        .withf(|resource| {
                            resource.kind == ResourceKind::File
                                && resource.entity_id == 7
                                && resource.owner_id == Some(0)
                                && resource.visibility == Visibility::Private
                                && resource.auth_parent.is_none()
                        })
                        .return_once(move |resource| {
                            let stored = if already_exists {
                                Err(RepositoryError::AlreadyExist)
                            } else {
                                Ok(Resource::from_stored(
                                    1,
                                    resource.kind,
                                    resource.entity_id,
                                    resource.owner_id,
                                    None,
                                    resource.visibility,
                                ))
                            };
                            Box::pin(async move { stored })
                        });
                    unit_of_work.resources = resources;
                })(&mut uow, resource_exists);
                let committed = Arc::clone(&uow.committed);
                Ok((uow, committed))
            })("track.mp3", "audio/mpeg", 5, false)?;
        storing
            .audios
            .expect_create()
            .times(1)
            .withf(|audio| audio.bit_depth().is_none() && audio.block_size().is_none())
            .returning(|audio| Box::pin(async move { Ok(audio) }));
        let mut source = MockMediaSource::new();
        (move |source: &mut MockMediaSource, entries: Vec<MediaEntry>| {
            source.expect_walk().times(1).returning(move || {
                let found = entries.clone();
                Box::pin(async move { Ok(Some(found)) })
            });
        })(&mut source, vec![entry("track.mp3", 5)]);
        let mut sniffer = MockContentTypeSniffer::new();
        (move |sniffer: &mut MockContentTypeSniffer, mime_type_id: &'static str| {
            sniffer
                .expect_sniff()
                .times(1)
                .returning(move |_| Box::pin(async move { Ok(Some(mime_type_id.to_owned())) }));
        })(&mut sniffer, "audio/mpeg");
        let mut probe = MockMediaProbe::new();
        probe
            .expect_audio()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Some(probed_audio_without_measurements())) }));
        let use_case = use_case(
            factory(vec![
                (move |files: Vec<File>| -> TestUow {
                    let mut uow = (move |files: Vec<File>| -> TestUow {
                        let mut uow = TestUow::default();
                        uow.files.expect_search().times(1).returning(move |_| {
                            let found = files.clone();
                            Box::pin(async move { Ok(found) })
                        });
                        uow
                    })(files);
                    uow.mime_types
                        .expect_search()
                        .times(1)
                        .returning(|_| Box::pin(async { Ok(supported_mime_types()) }));
                    uow
                })(Vec::new()),
                storing,
            ]),
            source,
            sniffer,
            probe,
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Scan))
            .await?;

        // Assert
        assert_eq!(report.registered(), 1);
        assert!(committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn scan_skips_a_file_that_is_not_media() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut source = MockMediaSource::new();
        (move |source: &mut MockMediaSource, entries: Vec<MediaEntry>| {
            source.expect_walk().times(1).returning(move || {
                let found = entries.clone();
                Box::pin(async move { Ok(Some(found)) })
            });
        })(&mut source, vec![entry("notes.txt", 3)]);
        let mut sniffer = MockContentTypeSniffer::new();
        (move |sniffer: &mut MockContentTypeSniffer, mime_type_id: &'static str| {
            sniffer
                .expect_sniff()
                .times(1)
                .returning(move |_| Box::pin(async move { Ok(Some(mime_type_id.to_owned())) }));
        })(&mut sniffer, "text/plain");
        let mut probe = MockMediaProbe::new();
        probe.expect_image().times(0);
        let use_case = use_case(
            factory(vec![(move |files: Vec<File>| -> TestUow {
                let mut uow = (move |files: Vec<File>| -> TestUow {
                    let mut uow = TestUow::default();
                    uow.files.expect_search().times(1).returning(move |_| {
                        let found = files.clone();
                        Box::pin(async move { Ok(found) })
                    });
                    uow
                })(files);
                uow.mime_types
                    .expect_search()
                    .times(1)
                    .returning(|_| Box::pin(async { Ok(supported_mime_types()) }));
                uow
            })(Vec::new())]),
            source,
            sniffer,
            probe,
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Scan))
            .await?;

        // Assert
        assert_eq!(report.registered(), 0);
        assert_eq!(report.skipped(), 1);
        Ok(())
    }

    #[tokio::test]
    async fn scan_skips_an_image_the_probe_cannot_decode() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut source = MockMediaSource::new();
        (move |source: &mut MockMediaSource, entries: Vec<MediaEntry>| {
            source.expect_walk().times(1).returning(move || {
                let found = entries.clone();
                Box::pin(async move { Ok(Some(found)) })
            });
        })(&mut source, vec![entry("broken.png", 3)]);
        let mut sniffer = MockContentTypeSniffer::new();
        (move |sniffer: &mut MockContentTypeSniffer, mime_type_id: &'static str| {
            sniffer
                .expect_sniff()
                .times(1)
                .returning(move |_| Box::pin(async move { Ok(Some(mime_type_id.to_owned())) }));
        })(&mut sniffer, "image/png");
        let mut probe = MockMediaProbe::new();
        probe
            .expect_image()
            .times(1)
            .returning(|_| Box::pin(async { Err(MediaProbeError::UnsupportedMedia) }));
        let use_case = use_case(
            factory(vec![(move |files: Vec<File>| -> TestUow {
                let mut uow = (move |files: Vec<File>| -> TestUow {
                    let mut uow = TestUow::default();
                    uow.files.expect_search().times(1).returning(move |_| {
                        let found = files.clone();
                        Box::pin(async move { Ok(found) })
                    });
                    uow
                })(files);
                uow.mime_types
                    .expect_search()
                    .times(1)
                    .returning(|_| Box::pin(async { Ok(supported_mime_types()) }));
                uow
            })(Vec::new())]),
            source,
            sniffer,
            probe,
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Scan))
            .await?;

        // Assert: neither the file nor the media row is recorded.
        assert_eq!(report.registered(), 0);
        assert_eq!(report.skipped(), 1);
        Ok(())
    }

    #[tokio::test]
    async fn scan_skips_a_file_whose_probe_times_out() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut source = MockMediaSource::new();
        (move |source: &mut MockMediaSource, entries: Vec<MediaEntry>| {
            source.expect_walk().times(1).returning(move || {
                let found = entries.clone();
                Box::pin(async move { Ok(Some(found)) })
            });
        })(&mut source, vec![entry("slow.mp4", 3)]);
        let mut sniffer = MockContentTypeSniffer::new();
        (move |sniffer: &mut MockContentTypeSniffer, mime_type_id: &'static str| {
            sniffer
                .expect_sniff()
                .times(1)
                .returning(move |_| Box::pin(async move { Ok(Some(mime_type_id.to_owned())) }));
        })(&mut sniffer, "video/mp4");
        let mut probe = MockMediaProbe::new();
        probe
            .expect_video()
            .times(1)
            .returning(|_| Box::pin(async { Err(MediaProbeError::Timeout) }));
        let use_case = use_case(
            factory(vec![(move |files: Vec<File>| -> TestUow {
                let mut uow = (move |files: Vec<File>| -> TestUow {
                    let mut uow = TestUow::default();
                    uow.files.expect_search().times(1).returning(move |_| {
                        let found = files.clone();
                        Box::pin(async move { Ok(found) })
                    });
                    uow
                })(files);
                uow.mime_types
                    .expect_search()
                    .times(1)
                    .returning(|_| Box::pin(async { Ok(supported_mime_types()) }));
                uow
            })(Vec::new())]),
            source,
            sniffer,
            probe,
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Scan))
            .await?;

        // Assert: a timeout skips one file, it does not abort the scan.
        assert_eq!(report.skipped(), 1);
        Ok(())
    }

    #[tokio::test]
    async fn scan_skips_an_unsupported_mime_type_without_probing() -> Result<(), Box<dyn Error>> {
        // Arrange: the sniffer recognises the content, but the datastore's
        let (mut storing, committed) =
            (move |path: &'static str,
                   mime_type_id: &'static str,
                   size_bytes: i64,
                   resource_exists: bool|
                  -> Result<(TestUow, Arc<AtomicBool>), Box<dyn Error>> {
                let root = User::try_new(0, "root".to_owned(), None, 0, Role::Admin)?;
                let mut uow = TestUow::default();
                uow.users.expect_search().times(1).returning(move |_| {
                    let found = root.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
                uow.files
                    .expect_create()
                    .times(1)
                    .withf(move |file| {
                        file.origin() == Origin::Scanned
                            && file.user_id() == 0
                            && file.size_bytes() == size_bytes
                            && file.modified_at() == instant()
                            && file.mime_type_id() == mime_type_id
                            && file.integrity_hash().is_none()
                    })
                    .returning(move |_| {
                        let stored = registered_file(path, mime_type_id, size_bytes)
                            .map_err(|_| RepositoryError::OperationFailed);
                        Box::pin(async move { stored })
                    });
                (move |unit_of_work: &mut TestUow, already_exists: bool| {
                    let mut resources = MockResourceRepository::new();
                    resources
                        .expect_create()
                        .times(1)
                        .withf(|resource| {
                            resource.kind == ResourceKind::File
                                && resource.entity_id == 7
                                && resource.owner_id == Some(0)
                                && resource.visibility == Visibility::Private
                                && resource.auth_parent.is_none()
                        })
                        .return_once(move |resource| {
                            let stored = if already_exists {
                                Err(RepositoryError::AlreadyExist)
                            } else {
                                Ok(Resource::from_stored(
                                    1,
                                    resource.kind,
                                    resource.entity_id,
                                    resource.owner_id,
                                    None,
                                    resource.visibility,
                                ))
                            };
                            Box::pin(async move { stored })
                        });
                    unit_of_work.resources = resources;
                })(&mut uow, resource_exists);
                let committed = Arc::clone(&uow.committed);
                Ok((uow, committed))
            })("photo.png", "image/png", 3, false)?;
        storing
            .images
            .expect_create()
            .times(1)
            .returning(|image| Box::pin(async move { Ok(image) }));
        let mut source = MockMediaSource::new();
        (move |source: &mut MockMediaSource, entries: Vec<MediaEntry>| {
            source.expect_walk().times(1).returning(move || {
                let found = entries.clone();
                Box::pin(async move { Ok(Some(found)) })
            });
        })(
            &mut source,
            vec![entry("track.flac", 5), entry("photo.png", 3)],
        );
        let mut sniffer = MockContentTypeSniffer::new();
        sniffer.expect_sniff().times(2).returning(|path| {
            let mime_type = fixture_mime_type(path);
            Box::pin(async move { Ok(Some(mime_type.to_owned())) })
        });
        let mut probe = MockMediaProbe::new();
        probe.expect_audio().times(0);
        probe
            .expect_image()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Some(probed_image())) }));
        let use_case = use_case(
            factory(vec![
                (move |files: Vec<File>| -> TestUow {
                    let mut uow = (move |files: Vec<File>| -> TestUow {
                        let mut uow = TestUow::default();
                        uow.files.expect_search().times(1).returning(move |_| {
                            let found = files.clone();
                            Box::pin(async move { Ok(found) })
                        });
                        uow
                    })(files);
                    uow.mime_types
                        .expect_search()
                        .times(1)
                        .returning(|_| Box::pin(async { Ok(supported_mime_types()) }));
                    uow
                })(Vec::new()),
                storing,
            ]),
            source,
            sniffer,
            probe,
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Scan))
            .await?;

        // Assert: the unsupported type is skipped before any probe, and the
        assert_eq!(report.skipped(), 1);
        assert_eq!(report.registered(), 1);
        assert!(committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn scan_skips_a_file_the_sniffer_cannot_read() -> Result<(), Box<dyn Error>> {
        // Arrange: one file cannot be read, its neighbour can.
        let (mut storing, committed) =
            (move |path: &'static str,
                   mime_type_id: &'static str,
                   size_bytes: i64,
                   resource_exists: bool|
                  -> Result<(TestUow, Arc<AtomicBool>), Box<dyn Error>> {
                let root = User::try_new(0, "root".to_owned(), None, 0, Role::Admin)?;
                let mut uow = TestUow::default();
                uow.users.expect_search().times(1).returning(move |_| {
                    let found = root.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
                uow.files
                    .expect_create()
                    .times(1)
                    .withf(move |file| {
                        file.origin() == Origin::Scanned
                            && file.user_id() == 0
                            && file.size_bytes() == size_bytes
                            && file.modified_at() == instant()
                            && file.mime_type_id() == mime_type_id
                            && file.integrity_hash().is_none()
                    })
                    .returning(move |_| {
                        let stored = registered_file(path, mime_type_id, size_bytes)
                            .map_err(|_| RepositoryError::OperationFailed);
                        Box::pin(async move { stored })
                    });
                (move |unit_of_work: &mut TestUow, already_exists: bool| {
                    let mut resources = MockResourceRepository::new();
                    resources
                        .expect_create()
                        .times(1)
                        .withf(|resource| {
                            resource.kind == ResourceKind::File
                                && resource.entity_id == 7
                                && resource.owner_id == Some(0)
                                && resource.visibility == Visibility::Private
                                && resource.auth_parent.is_none()
                        })
                        .return_once(move |resource| {
                            let stored = if already_exists {
                                Err(RepositoryError::AlreadyExist)
                            } else {
                                Ok(Resource::from_stored(
                                    1,
                                    resource.kind,
                                    resource.entity_id,
                                    resource.owner_id,
                                    None,
                                    resource.visibility,
                                ))
                            };
                            Box::pin(async move { stored })
                        });
                    unit_of_work.resources = resources;
                })(&mut uow, resource_exists);
                let committed = Arc::clone(&uow.committed);
                Ok((uow, committed))
            })("photo.png", "image/png", 3, false)?;
        storing
            .images
            .expect_create()
            .times(1)
            .returning(|image| Box::pin(async move { Ok(image) }));
        let mut source = MockMediaSource::new();
        (move |source: &mut MockMediaSource, entries: Vec<MediaEntry>| {
            source.expect_walk().times(1).returning(move || {
                let found = entries.clone();
                Box::pin(async move { Ok(Some(found)) })
            });
        })(
            &mut source,
            vec![entry("secret.png", 3), entry("photo.png", 3)],
        );
        let mut sniffer = MockContentTypeSniffer::new();
        sniffer.expect_sniff().times(2).returning(|path| {
            let result = sniff_fixture(path);
            Box::pin(async move { result })
        });
        let mut probe = MockMediaProbe::new();
        probe
            .expect_image()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Some(probed_image())) }));
        let use_case = use_case(
            factory(vec![
                (move |files: Vec<File>| -> TestUow {
                    let mut uow = (move |files: Vec<File>| -> TestUow {
                        let mut uow = TestUow::default();
                        uow.files.expect_search().times(1).returning(move |_| {
                            let found = files.clone();
                            Box::pin(async move { Ok(found) })
                        });
                        uow
                    })(files);
                    uow.mime_types
                        .expect_search()
                        .times(1)
                        .returning(|_| Box::pin(async { Ok(supported_mime_types()) }));
                    uow
                })(Vec::new()),
                storing,
            ]),
            source,
            sniffer,
            probe,
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Scan))
            .await?;

        // Assert: the unreadable file is skipped, the scan continues.
        assert_eq!(report.skipped(), 1);
        assert_eq!(report.registered(), 1);
        assert!(committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn scan_skips_a_file_whose_registration_is_rejected() -> Result<(), Box<dyn Error>> {
        // Arrange: the datastore rejects the first file's insert.
        let root = User::try_new(0, "root".to_owned(), None, 0, Role::Admin)?;
        let mut rejecting = TestUow::default();
        rejecting
            .users
            .expect_search()
            .times(1)
            .returning(move |_| {
                let found = root.clone();
                Box::pin(async move { Ok(vec![found]) })
            });
        rejecting
            .files
            .expect_create()
            .times(1)
            .returning(|_| Box::pin(async { Err(RepositoryError::DataIntegrityViolation) }));
        let (mut storing, committed) =
            (move |path: &'static str,
                   mime_type_id: &'static str,
                   size_bytes: i64,
                   resource_exists: bool|
                  -> Result<(TestUow, Arc<AtomicBool>), Box<dyn Error>> {
                let root = User::try_new(0, "root".to_owned(), None, 0, Role::Admin)?;
                let mut uow = TestUow::default();
                uow.users.expect_search().times(1).returning(move |_| {
                    let found = root.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
                uow.files
                    .expect_create()
                    .times(1)
                    .withf(move |file| {
                        file.origin() == Origin::Scanned
                            && file.user_id() == 0
                            && file.size_bytes() == size_bytes
                            && file.modified_at() == instant()
                            && file.mime_type_id() == mime_type_id
                            && file.integrity_hash().is_none()
                    })
                    .returning(move |_| {
                        let stored = registered_file(path, mime_type_id, size_bytes)
                            .map_err(|_| RepositoryError::OperationFailed);
                        Box::pin(async move { stored })
                    });
                (move |unit_of_work: &mut TestUow, already_exists: bool| {
                    let mut resources = MockResourceRepository::new();
                    resources
                        .expect_create()
                        .times(1)
                        .withf(|resource| {
                            resource.kind == ResourceKind::File
                                && resource.entity_id == 7
                                && resource.owner_id == Some(0)
                                && resource.visibility == Visibility::Private
                                && resource.auth_parent.is_none()
                        })
                        .return_once(move |resource| {
                            let stored = if already_exists {
                                Err(RepositoryError::AlreadyExist)
                            } else {
                                Ok(Resource::from_stored(
                                    1,
                                    resource.kind,
                                    resource.entity_id,
                                    resource.owner_id,
                                    None,
                                    resource.visibility,
                                ))
                            };
                            Box::pin(async move { stored })
                        });
                    unit_of_work.resources = resources;
                })(&mut uow, resource_exists);
                let committed = Arc::clone(&uow.committed);
                Ok((uow, committed))
            })("good.png", "image/png", 3, false)?;
        storing
            .images
            .expect_create()
            .times(1)
            .returning(|image| Box::pin(async move { Ok(image) }));
        let mut source = MockMediaSource::new();
        (move |source: &mut MockMediaSource, entries: Vec<MediaEntry>| {
            source.expect_walk().times(1).returning(move || {
                let found = entries.clone();
                Box::pin(async move { Ok(Some(found)) })
            });
        })(&mut source, vec![entry("bad.png", 3), entry("good.png", 3)]);
        let mut sniffer = MockContentTypeSniffer::new();
        sniffer
            .expect_sniff()
            .times(2)
            .returning(|_| Box::pin(async { Ok(Some("image/png".to_owned())) }));
        let mut probe = MockMediaProbe::new();
        probe
            .expect_image()
            .times(2)
            .returning(|_| Box::pin(async { Ok(Some(probed_image())) }));
        let use_case = use_case(
            factory(vec![
                (move |files: Vec<File>| -> TestUow {
                    let mut uow = (move |files: Vec<File>| -> TestUow {
                        let mut uow = TestUow::default();
                        uow.files.expect_search().times(1).returning(move |_| {
                            let found = files.clone();
                            Box::pin(async move { Ok(found) })
                        });
                        uow
                    })(files);
                    uow.mime_types
                        .expect_search()
                        .times(1)
                        .returning(|_| Box::pin(async { Ok(supported_mime_types()) }));
                    uow
                })(Vec::new()),
                rejecting,
                storing,
            ]),
            source,
            sniffer,
            probe,
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Scan))
            .await?;

        // Assert: the rejected file is skipped, and the next file still
        assert_eq!(report.skipped(), 1);
        assert_eq!(report.registered(), 1);
        assert!(committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn scan_reports_a_matching_file_as_untouched() -> Result<(), Box<dyn Error>> {
        // Arrange: the file is already recorded, so this pass is a rescan and
        let file = registered_file("photo.png", "image/png", 3)?;
        let mut images = MockImageRepository::new();
        images
            .expect_search()
            .times(1)
            .withf(|filter: &ImageFilter| filter.file_id == Some(7))
            .returning(|_| {
                let image = Image::try_new(
                    3,
                    "photo.png".to_owned(),
                    640,
                    480,
                    Orientation::Landscape,
                    NaiveDate::from_ymd_opt(2026, 10, 28).unwrap_or_default(),
                    7,
                    None,
                )
                .map_err(|_| RepositoryError::DataIntegrityViolation);
                Box::pin(async move { image.map(|found| vec![found]) })
            });
        let mut media = TestUow {
            images,
            resources: MockResourceRepository::new(),
            ..TestUow::default()
        };
        media.resources.expect_create().times(0);
        let mut source = MockMediaSource::new();
        (move |source: &mut MockMediaSource, entries: Vec<MediaEntry>| {
            source.expect_walk().times(1).returning(move || {
                let found = entries.clone();
                Box::pin(async move { Ok(Some(found)) })
            });
        })(&mut source, vec![entry("photo.png", 3)]);
        let use_case = use_case(
            factory(vec![
                (move |files: Vec<File>| -> TestUow {
                    let mut uow = (move |files: Vec<File>| -> TestUow {
                        let mut uow = TestUow::default();
                        uow.files.expect_search().times(1).returning(move |_| {
                            let found = files.clone();
                            Box::pin(async move { Ok(found) })
                        });
                        uow
                    })(files);
                    uow.mime_types
                        .expect_search()
                        .times(1)
                        .returning(|_| Box::pin(async { Ok(supported_mime_types()) }));
                    uow
                })(vec![file]),
                media,
            ]),
            source,
            MockContentTypeSniffer::new(),
            MockMediaProbe::new(),
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Scan))
            .await?;

        // Assert
        assert_eq!(report.untouched(), 1);
        assert_eq!(report.registered(), 0);
        Ok(())
    }

    #[tokio::test]
    async fn scan_tolerates_an_existing_file_resource() -> Result<(), Box<dyn Error>> {
        // Arrange: the file row is new but its resource already exists, which a
        let (mut storing, committed) =
            (move |path: &'static str,
                   mime_type_id: &'static str,
                   size_bytes: i64,
                   resource_exists: bool|
                  -> Result<(TestUow, Arc<AtomicBool>), Box<dyn Error>> {
                let root = User::try_new(0, "root".to_owned(), None, 0, Role::Admin)?;
                let mut uow = TestUow::default();
                uow.users.expect_search().times(1).returning(move |_| {
                    let found = root.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
                uow.files
                    .expect_create()
                    .times(1)
                    .withf(move |file| {
                        file.origin() == Origin::Scanned
                            && file.user_id() == 0
                            && file.size_bytes() == size_bytes
                            && file.modified_at() == instant()
                            && file.mime_type_id() == mime_type_id
                            && file.integrity_hash().is_none()
                    })
                    .returning(move |_| {
                        let stored = registered_file(path, mime_type_id, size_bytes)
                            .map_err(|_| RepositoryError::OperationFailed);
                        Box::pin(async move { stored })
                    });
                (move |unit_of_work: &mut TestUow, already_exists: bool| {
                    let mut resources = MockResourceRepository::new();
                    resources
                        .expect_create()
                        .times(1)
                        .withf(|resource| {
                            resource.kind == ResourceKind::File
                                && resource.entity_id == 7
                                && resource.owner_id == Some(0)
                                && resource.visibility == Visibility::Private
                                && resource.auth_parent.is_none()
                        })
                        .return_once(move |resource| {
                            let stored = if already_exists {
                                Err(RepositoryError::AlreadyExist)
                            } else {
                                Ok(Resource::from_stored(
                                    1,
                                    resource.kind,
                                    resource.entity_id,
                                    resource.owner_id,
                                    None,
                                    resource.visibility,
                                ))
                            };
                            Box::pin(async move { stored })
                        });
                    unit_of_work.resources = resources;
                })(&mut uow, resource_exists);
                let committed = Arc::clone(&uow.committed);
                Ok((uow, committed))
            })("photo.png", "image/png", 3, true)?;
        storing
            .images
            .expect_create()
            .times(1)
            .returning(|image| Box::pin(async move { Ok(image) }));
        let mut source = MockMediaSource::new();
        (move |source: &mut MockMediaSource, entries: Vec<MediaEntry>| {
            source.expect_walk().times(1).returning(move || {
                let found = entries.clone();
                Box::pin(async move { Ok(Some(found)) })
            });
        })(&mut source, vec![entry("photo.png", 3)]);
        let mut sniffer = MockContentTypeSniffer::new();
        (move |sniffer: &mut MockContentTypeSniffer, mime_type_id: &'static str| {
            sniffer
                .expect_sniff()
                .times(1)
                .returning(move |_| Box::pin(async move { Ok(Some(mime_type_id.to_owned())) }));
        })(&mut sniffer, "image/png");
        let mut probe = MockMediaProbe::new();
        probe
            .expect_image()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Some(probed_image())) }));
        let use_case = use_case(
            factory(vec![
                (move |files: Vec<File>| -> TestUow {
                    let mut uow = (move |files: Vec<File>| -> TestUow {
                        let mut uow = TestUow::default();
                        uow.files.expect_search().times(1).returning(move |_| {
                            let found = files.clone();
                            Box::pin(async move { Ok(found) })
                        });
                        uow
                    })(files);
                    uow.mime_types
                        .expect_search()
                        .times(1)
                        .returning(|_| Box::pin(async { Ok(supported_mime_types()) }));
                    uow
                })(Vec::new()),
                storing,
            ]),
            source,
            sniffer,
            probe,
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Scan))
            .await?;

        // Assert: the file is still registered and the transaction commits.
        assert_eq!(report.registered(), 1);
        assert!(committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn scan_reports_a_changed_file_without_writing() -> Result<(), Box<dyn Error>> {
        // Arrange: the recorded size differs from the file's.
        let file = registered_file("photo.png", "image/png", 99)?;
        let mut source = MockMediaSource::new();
        (move |source: &mut MockMediaSource, entries: Vec<MediaEntry>| {
            source.expect_walk().times(1).returning(move || {
                let found = entries.clone();
                Box::pin(async move { Ok(Some(found)) })
            });
        })(&mut source, vec![entry("photo.png", 3)]);
        let use_case = use_case(
            factory(vec![(move |files: Vec<File>| -> TestUow {
                let mut uow = (move |files: Vec<File>| -> TestUow {
                    let mut uow = TestUow::default();
                    uow.files.expect_search().times(1).returning(move |_| {
                        let found = files.clone();
                        Box::pin(async move { Ok(found) })
                    });
                    uow
                })(files);
                uow.mime_types
                    .expect_search()
                    .times(1)
                    .returning(|_| Box::pin(async { Ok(supported_mime_types()) }));
                uow
            })(vec![file])]),
            source,
            MockContentTypeSniffer::new(),
            MockMediaProbe::new(),
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Scan))
            .await?;

        // Assert
        assert_eq!(report.changed(), 1);
        assert_eq!(report.registered(), 0);
        Ok(())
    }

    #[tokio::test]
    async fn scan_removes_a_registered_file_that_is_gone() -> Result<(), Box<dyn Error>> {
        // Arrange: the root no longer holds the file the record names.
        let file = registered_file("gone.png", "image/png", 3)?;
        let mut source = MockMediaSource::new();
        (move |source: &mut MockMediaSource, entries: Vec<MediaEntry>| {
            source.expect_walk().times(1).returning(move || {
                let found = entries.clone();
                Box::pin(async move { Ok(Some(found)) })
            });
        })(&mut source, Vec::new());
        let mut removing = TestUow::default();
        let mut images = MockImageRepository::new();
        images
            .expect_search()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        removing.images = images;
        removing
            .videos
            .expect_search()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        removing
            .audios
            .expect_search()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        removing
            .files
            .expect_delete()
            .times(1)
            .returning(|_| Box::pin(async { Ok(true) }));
        let committed = Arc::clone(&removing.committed);
        let use_case = use_case(
            factory(vec![
                (move |files: Vec<File>| -> TestUow {
                    let mut uow = (move |files: Vec<File>| -> TestUow {
                        let mut uow = TestUow::default();
                        uow.files.expect_search().times(1).returning(move |_| {
                            let found = files.clone();
                            Box::pin(async move { Ok(found) })
                        });
                        uow
                    })(files);
                    uow.mime_types
                        .expect_search()
                        .times(1)
                        .returning(|_| Box::pin(async { Ok(supported_mime_types()) }));
                    uow
                })(vec![file]),
                removing,
            ]),
            source,
            MockContentTypeSniffer::new(),
            MockMediaProbe::new(),
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Scan))
            .await?;

        // Assert: the record and its dependents are removed.
        assert_eq!(report.removed(), 1);
        assert_eq!(report.missing(), 0);
        assert!(committed.load(Ordering::SeqCst));
        Ok(())
    }

    // proves: SCN-MEDIA-INGEST-010-A — Recovery
    #[tokio::test]
    async fn scan_completes_a_registered_audio_file_without_its_row() -> Result<(), Box<dyn Error>>
    {
        // Arrange: an uploaded audio file has a file row but no audio row.
        let file = registered_file("track.mp3", "audio/mpeg", 5)?;
        let mut media = TestUow::default();
        media
            .audios
            .expect_search()
            .times(1)
            .withf(|filter: &AudioFilter| filter.file_id == Some(7))
            .returning(|_| Box::pin(async { Ok(Vec::new()) }));
        let mut storing = TestUow::default();
        storing
            .audios
            .expect_create()
            .times(1)
            .withf(|audio| audio.file_id() == 7 && audio.bit_depth().is_none())
            .returning(|audio| Box::pin(async move { Ok(audio) }));
        let committed = Arc::clone(&storing.committed);
        let mut source = MockMediaSource::new();
        (move |source: &mut MockMediaSource, entries: Vec<MediaEntry>| {
            source.expect_walk().times(1).returning(move || {
                let found = entries.clone();
                Box::pin(async move { Ok(Some(found)) })
            });
        })(&mut source, vec![entry("track.mp3", 5)]);
        let mut probe = MockMediaProbe::new();
        probe
            .expect_audio()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Some(probed_audio_without_measurements())) }));
        let use_case = use_case(
            factory(vec![
                (move |files: Vec<File>| -> TestUow {
                    let mut uow = (move |files: Vec<File>| -> TestUow {
                        let mut uow = TestUow::default();
                        uow.files.expect_search().times(1).returning(move |_| {
                            let found = files.clone();
                            Box::pin(async move { Ok(found) })
                        });
                        uow
                    })(files);
                    uow.mime_types
                        .expect_search()
                        .times(1)
                        .returning(|_| Box::pin(async { Ok(supported_mime_types()) }));
                    uow
                })(vec![file]),
                media,
                storing,
            ]),
            source,
            MockContentTypeSniffer::new(),
            probe,
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Scan))
            .await?;

        // Assert: completed, not untouched.
        assert_eq!(report.completed(), 1);
        assert_eq!(report.untouched(), 0);
        assert!(committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn path_request_registers_a_file_that_appeared() -> Result<(), Box<dyn Error>> {
        // Arrange
        let (mut storing, committed) =
            (move |path: &'static str,
                   mime_type_id: &'static str,
                   size_bytes: i64,
                   resource_exists: bool|
                  -> Result<(TestUow, Arc<AtomicBool>), Box<dyn Error>> {
                let root = User::try_new(0, "root".to_owned(), None, 0, Role::Admin)?;
                let mut uow = TestUow::default();
                uow.users.expect_search().times(1).returning(move |_| {
                    let found = root.clone();
                    Box::pin(async move { Ok(vec![found]) })
                });
                uow.files
                    .expect_create()
                    .times(1)
                    .withf(move |file| {
                        file.origin() == Origin::Scanned
                            && file.user_id() == 0
                            && file.size_bytes() == size_bytes
                            && file.modified_at() == instant()
                            && file.mime_type_id() == mime_type_id
                            && file.integrity_hash().is_none()
                    })
                    .returning(move |_| {
                        let stored = registered_file(path, mime_type_id, size_bytes)
                            .map_err(|_| RepositoryError::OperationFailed);
                        Box::pin(async move { stored })
                    });
                (move |unit_of_work: &mut TestUow, already_exists: bool| {
                    let mut resources = MockResourceRepository::new();
                    resources
                        .expect_create()
                        .times(1)
                        .withf(|resource| {
                            resource.kind == ResourceKind::File
                                && resource.entity_id == 7
                                && resource.owner_id == Some(0)
                                && resource.visibility == Visibility::Private
                                && resource.auth_parent.is_none()
                        })
                        .return_once(move |resource| {
                            let stored = if already_exists {
                                Err(RepositoryError::AlreadyExist)
                            } else {
                                Ok(Resource::from_stored(
                                    1,
                                    resource.kind,
                                    resource.entity_id,
                                    resource.owner_id,
                                    None,
                                    resource.visibility,
                                ))
                            };
                            Box::pin(async move { stored })
                        });
                    unit_of_work.resources = resources;
                })(&mut uow, resource_exists);
                let committed = Arc::clone(&uow.committed);
                Ok((uow, committed))
            })("new.png", "image/png", 3, false)?;
        storing
            .images
            .expect_create()
            .times(1)
            .returning(|image| Box::pin(async move { Ok(image) }));
        let mut source = MockMediaSource::new();
        source
            .expect_stat()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Some(entry("new.png", 3))) }));
        let mut sniffer = MockContentTypeSniffer::new();
        (move |sniffer: &mut MockContentTypeSniffer, mime_type_id: &'static str| {
            sniffer
                .expect_sniff()
                .times(1)
                .returning(move |_| Box::pin(async move { Ok(Some(mime_type_id.to_owned())) }));
        })(&mut sniffer, "image/png");
        let mut probe = MockMediaProbe::new();
        probe
            .expect_image()
            .times(1)
            .returning(|_| Box::pin(async { Ok(Some(probed_image())) }));
        let use_case = use_case(
            factory(vec![
                (move || -> TestUow {
                    let mut uow = TestUow::default();
                    uow.mime_types
                        .expect_search()
                        .times(1)
                        .returning(|_| Box::pin(async { Ok(supported_mime_types()) }));
                    uow
                })(),
                (move |files: Vec<File>| -> TestUow {
                    let mut uow = TestUow::default();
                    uow.files.expect_search().times(1).returning(move |_| {
                        let found = files.clone();
                        Box::pin(async move { Ok(found) })
                    });
                    uow
                })(Vec::new()),
                storing,
            ]),
            source,
            sniffer,
            probe,
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Path(
                "new.png".to_owned(),
            )))
            .await?;

        // Assert
        assert_eq!(report.registered(), 1);
        assert!(committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn rename_updates_the_recorded_location_in_place() -> Result<(), Box<dyn Error>> {
        // Arrange
        let file = registered_file("old.png", "image/png", 3)?;
        let mut writing = TestUow::default();
        writing
            .files
            .expect_save()
            .times(1)
            .withf(|saved| saved.id() == 7 && saved.path() == "new.png")
            .returning(|saved| Box::pin(async move { Ok(saved) }));
        let committed = Arc::clone(&writing.committed);
        let use_case = use_case(
            factory(vec![
                (move |files: Vec<File>| -> TestUow {
                    let mut uow = TestUow::default();
                    uow.files.expect_search().times(1).returning(move |_| {
                        let found = files.clone();
                        Box::pin(async move { Ok(found) })
                    });
                    uow
                })(vec![file]),
                writing,
            ]),
            MockMediaSource::new(),
            MockContentTypeSniffer::new(),
            MockMediaProbe::new(),
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Rename {
                from: "old.png".to_owned(),
                to: "new.png".to_owned(),
            }))
            .await?;

        // Assert
        assert_eq!(report.untouched(), 1);
        assert!(committed.load(Ordering::SeqCst));
        Ok(())
    }

    #[tokio::test]
    async fn a_failed_removal_retains_the_record_and_reports_missing() -> Result<(), Box<dyn Error>>
    {
        // Arrange: a removal event names a registered file, but the cascade
        let file = registered_file("gone.png", "image/png", 3)?;
        let mut failing = TestUow::default();
        let mut images = MockImageRepository::new();
        images
            .expect_search()
            .times(1)
            .returning(|_| Box::pin(async { Err(RepositoryError::OperationFailed) }));
        failing.images = images;
        let use_case = use_case(
            factory(vec![
                (move |files: Vec<File>| -> TestUow {
                    let mut uow = TestUow::default();
                    uow.files.expect_search().times(1).returning(move |_| {
                        let found = files.clone();
                        Box::pin(async move { Ok(found) })
                    });
                    uow
                })(vec![file]),
                failing,
            ]),
            MockMediaSource::new(),
            MockContentTypeSniffer::new(),
            MockMediaProbe::new(),
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Remove(
                "gone.png".to_owned(),
            )))
            .await?;

        // Assert: the failure keeps the record and is reported as missing.
        assert_eq!(report.missing(), 1);
        assert_eq!(report.removed(), 0);
        Ok(())
    }

    #[tokio::test]
    #[traced_test]
    async fn ingest_reports_aggregate_counts_without_a_file_name() -> Result<(), Box<dyn Error>> {
        // Arrange: one skipped file named in the fixture.
        let mut source = MockMediaSource::new();
        (move |source: &mut MockMediaSource, entries: Vec<MediaEntry>| {
            source.expect_walk().times(1).returning(move || {
                let found = entries.clone();
                Box::pin(async move { Ok(Some(found)) })
            });
        })(&mut source, vec![entry("private-notes.txt", 3)]);
        let mut sniffer = MockContentTypeSniffer::new();
        (move |sniffer: &mut MockContentTypeSniffer, mime_type_id: &'static str| {
            sniffer
                .expect_sniff()
                .times(1)
                .returning(move |_| Box::pin(async move { Ok(Some(mime_type_id.to_owned())) }));
        })(&mut sniffer, "text/plain");
        let use_case = use_case(
            factory(vec![(move |files: Vec<File>| -> TestUow {
                let mut uow = (move |files: Vec<File>| -> TestUow {
                    let mut uow = TestUow::default();
                    uow.files.expect_search().times(1).returning(move |_| {
                        let found = files.clone();
                        Box::pin(async move { Ok(found) })
                    });
                    uow
                })(files);
                uow.mime_types
                    .expect_search()
                    .times(1)
                    .returning(|_| Box::pin(async { Ok(supported_mime_types()) }));
                uow
            })(Vec::new())]),
            source,
            sniffer,
            MockMediaProbe::new(),
        );
        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Scan))
            .await?;

        // Assert: the counters are present and no fixture name reached the sink.
        assert_eq!(report.skipped(), 1);
        logs_assert(|lines| {
            let count = lines
                .iter()
                .filter(|line| line.contains("event=\"ingest\""))
                .count();
            (count == 1)
                .then_some(())
                .ok_or_else(|| format!("expected exactly one ingest event, found {count}"))
        });
        assert!(logs_contain("registered=0"), "wrong registered count");
        assert!(logs_contain("completed=0"), "missing completed counter");
        assert!(logs_contain("untouched=0"), "missing untouched counter");
        assert!(logs_contain("changed=0"), "missing changed counter");
        assert!(logs_contain("missing=0"), "missing missing counter");
        assert!(logs_contain("skipped=1"), "wrong skipped count");
        assert!(
            !logs_contain("private-notes.txt"),
            "a file name reached the sink"
        );
        Ok(())
    }

    #[tokio::test]
    async fn a_file_without_a_digest_defaults_its_origin_to_scanned() -> Result<(), Box<dyn Error>>
    {
        // Act
        let stored = File::try_new(
            1,
            "film.mp4".to_owned(),
            2,
            false,
            "video/mp4".to_owned(),
            NaiveDate::from_ymd_opt(2026, 10, 28).unwrap_or_default(),
            42,
            instant(),
            None,
            None,
        )?;

        // Assert: an unlabelled row must never answer that the server stored it.
        assert!(stored.integrity_hash().is_none());
        assert_eq!(stored.origin(), Origin::Scanned);
        assert_eq!(stored.size_bytes(), 42);
        Ok(())
    }

    #[tokio::test]
    async fn a_file_rejects_a_negative_size() {
        // Act
        let result = File::try_new(
            1,
            "film.mp4".to_owned(),
            2,
            false,
            "video/mp4".to_owned(),
            NaiveDate::from_ymd_opt(2026, 10, 28).unwrap_or_default(),
            -1,
            instant(),
            None,
            None,
        );

        // Assert
        assert!(matches!(result, Err(FileError::InvalidSizeBytes)));
    }

    #[tokio::test]
    async fn an_audio_row_accepts_absent_and_non_power_of_two_measurements()
    -> Result<(), Box<dyn Error>> {
        // Act: `ffprobe` reports 1152 for MP3, which the old rule rejected.
        let present = Audio::try_new(
            1,
            "track.mp3".to_owned(),
            Some(1_000.0f64),
            "mp3".to_owned(),
            Some(44_100.0f64),
            Some(16),
            Some(1152),
            2,
        )?;
        let absent = Audio::try_new(
            2,
            "track.mp3".to_owned(),
            None,
            "mp3".to_owned(),
            None,
            None,
            None,
            3,
        )?;

        // Assert
        assert_eq!(present.duration_ms(), Some(1_000.0f64));
        assert_eq!(present.sample_rate_hz(), Some(44_100.0f64));
        assert_eq!(present.bit_depth(), Some(16));
        assert_eq!(present.block_size(), Some(1152));
        assert!(absent.duration_ms().is_none());
        assert!(absent.sample_rate_hz().is_none());
        assert!(absent.bit_depth().is_none());
        assert!(absent.block_size().is_none());
        Ok(())
    }

    // proves: SCN-AUDIO-002-D — Negative
    #[tokio::test]
    async fn an_audio_row_rejects_present_and_invalid_measurements() {
        // Act
        let duration = Audio::try_new(
            1,
            "track.mp3".to_owned(),
            Some(-1.0f64),
            "mp3".to_owned(),
            Some(44_100.0f64),
            None,
            None,
            2,
        );
        let sample_rate = Audio::try_new(
            2,
            "track.mp3".to_owned(),
            Some(1_000.0f64),
            "mp3".to_owned(),
            Some(-1.0f64),
            None,
            None,
            3,
        );
        let depth = Audio::try_new(
            3,
            "track.mp3".to_owned(),
            Some(1_000.0f64),
            "mp3".to_owned(),
            Some(44_100.0f64),
            Some(0),
            None,
            4,
        );
        let block = Audio::try_new(
            4,
            "track.mp3".to_owned(),
            Some(1_000.0f64),
            "mp3".to_owned(),
            Some(44_100.0f64),
            None,
            Some(-1),
            5,
        );
        let duration_positive_infinity = Audio::try_new(
            5,
            "track.mp3".to_owned(),
            Some(f64::INFINITY),
            "mp3".to_owned(),
            Some(44_100.0f64),
            None,
            None,
            6,
        );
        let duration_negative_infinity = Audio::try_new(
            6,
            "track.mp3".to_owned(),
            Some(f64::NEG_INFINITY),
            "mp3".to_owned(),
            Some(44_100.0f64),
            None,
            None,
            7,
        );
        let duration_nan = Audio::try_new(
            7,
            "track.mp3".to_owned(),
            Some(f64::NAN),
            "mp3".to_owned(),
            Some(44_100.0f64),
            None,
            None,
            8,
        );
        let sample_rate_positive_infinity = Audio::try_new(
            8,
            "track.mp3".to_owned(),
            Some(1_000.0f64),
            "mp3".to_owned(),
            Some(f64::INFINITY),
            None,
            None,
            9,
        );
        let sample_rate_negative_infinity = Audio::try_new(
            9,
            "track.mp3".to_owned(),
            Some(1_000.0f64),
            "mp3".to_owned(),
            Some(f64::NEG_INFINITY),
            None,
            None,
            10,
        );
        let sample_rate_nan = Audio::try_new(
            10,
            "track.mp3".to_owned(),
            Some(1_000.0f64),
            "mp3".to_owned(),
            Some(f64::NAN),
            None,
            None,
            11,
        );

        // Assert
        assert!(matches!(duration, Err(AudioError::DurationMsNegative)));
        assert!(matches!(sample_rate, Err(AudioError::SampleRateHzNegative)));
        assert!(matches!(depth, Err(AudioError::BitDepthNotPositive)));
        assert!(matches!(block, Err(AudioError::BlockSizeNotPositive)));
        assert!(matches!(
            duration_positive_infinity,
            Err(AudioError::DurationMsNotFinite)
        ));
        assert!(matches!(
            duration_negative_infinity,
            Err(AudioError::DurationMsNotFinite)
        ));
        assert!(matches!(duration_nan, Err(AudioError::DurationMsNotFinite)));
        assert!(matches!(
            sample_rate_positive_infinity,
            Err(AudioError::SampleRateHzNotFinite)
        ));
        assert!(matches!(
            sample_rate_negative_infinity,
            Err(AudioError::SampleRateHzNotFinite)
        ));
        assert!(matches!(
            sample_rate_nan,
            Err(AudioError::SampleRateHzNotFinite)
        ));
    }

    // proves: SCN-VIDEO-002-D — Negative
    #[tokio::test]
    async fn a_video_row_rejects_an_unrepresentable_measurement() {
        // Act: the content reports a measurement no stored video can represent.
        let duration_nan = Video::try_new(
            1,
            f64::NAN,
            "H264".to_owned(),
            30,
            640,
            480,
            "YCbCr".to_owned(),
            ScanType::Progressive,
            2,
            None,
        );
        let duration_positive_infinity = Video::try_new(
            2,
            f64::INFINITY,
            "H264".to_owned(),
            30,
            640,
            480,
            "YCbCr".to_owned(),
            ScanType::Progressive,
            3,
            None,
        );
        let duration_negative = Video::try_new(
            3,
            -1.0f64,
            "H264".to_owned(),
            30,
            640,
            480,
            "YCbCr".to_owned(),
            ScanType::Progressive,
            4,
            None,
        );
        let frame_count_not_positive = Video::try_new(
            4,
            1_000.0f64,
            "H264".to_owned(),
            0,
            640,
            480,
            "YCbCr".to_owned(),
            ScanType::Progressive,
            5,
            None,
        );
        let width_not_positive = Video::try_new(
            5,
            1_000.0f64,
            "H264".to_owned(),
            30,
            0,
            480,
            "YCbCr".to_owned(),
            ScanType::Progressive,
            6,
            None,
        );
        let height_not_positive = Video::try_new(
            6,
            1_000.0f64,
            "H264".to_owned(),
            30,
            640,
            0,
            "YCbCr".to_owned(),
            ScanType::Progressive,
            7,
            None,
        );

        // Assert: no video carrying that measurement is reported.
        assert!(
            duration_nan.is_err(),
            "a non-finite duration must be refused"
        );
        assert!(
            duration_positive_infinity.is_err(),
            "a non-finite duration must be refused"
        );
        assert!(
            duration_negative.is_err(),
            "a negative duration must be refused"
        );
        assert!(
            frame_count_not_positive.is_err(),
            "a non-positive frame count must be refused"
        );
        assert!(
            width_not_positive.is_err(),
            "a non-positive width must be refused"
        );
        assert!(
            height_not_positive.is_err(),
            "a non-positive height must be refused"
        );
    }

    // proves: SCN-MEDIA-INGEST-015-B — Recovery
    #[tokio::test]
    async fn scan_retains_the_record_of_every_failed_removal_and_continues()
    -> Result<(), Box<dyn Error>> {
        // Arrange: two registered files are gone from the root and neither deletion succeeds.
        let first = registered_file("gone.png", "image/png", 3)?;
        let second = File::try_new(
            8,
            "also-gone.png".to_owned(),
            0,
            false,
            "image/png".to_owned(),
            NaiveDate::from_ymd_opt(2026, 10, 28).unwrap_or_default(),
            3,
            instant(),
            None,
            None,
        )?;
        let mut source = MockMediaSource::new();
        source
            .expect_walk()
            .times(1)
            .returning(|| Box::pin(async { Ok(Some(Vec::<MediaEntry>::new())) }));
        let (failing_first, failing_second) = (move || -> (TestUow, TestUow) {
            let failing = move || -> TestUow {
                let mut uow = TestUow::default();
                uow.images
                    .expect_search()
                    .returning(|_| Box::pin(async { Ok(Vec::new()) }));
                uow.videos
                    .expect_search()
                    .returning(|_| Box::pin(async { Ok(Vec::new()) }));
                uow.audios
                    .expect_search()
                    .returning(|_| Box::pin(async { Ok(Vec::new()) }));
                uow.files
                    .expect_delete()
                    .times(1)
                    .returning(|_| Box::pin(async { Err(RepositoryError::OperationFailed) }));
                uow.galleries
                    .expect_delete_item()
                    .returning(|_| Box::pin(async { Ok(false) }));
                uow.images
                    .expect_delete()
                    .returning(|_| Box::pin(async { Ok(false) }));
                uow.videos
                    .expect_delete()
                    .returning(|_| Box::pin(async { Ok(false) }));
                uow.audios
                    .expect_delete()
                    .returning(|_| Box::pin(async { Ok(false) }));
                uow
            };
            (failing(), failing())
        })();
        let first_rolled_back = Arc::clone(&failing_first.rolled_back);
        let first_committed = Arc::clone(&failing_first.committed);
        let second_rolled_back = Arc::clone(&failing_second.rolled_back);
        let second_committed = Arc::clone(&failing_second.committed);
        let use_case = use_case(
            factory(vec![
                (move |files: Vec<File>| -> TestUow {
                    let mut uow = TestUow::default();
                    uow.files.expect_search().times(1).returning(move |_| {
                        let found = files.clone();
                        Box::pin(async move { Ok(found) })
                    });
                    uow.mime_types
                        .expect_search()
                        .times(1)
                        .returning(|_| Box::pin(async { Ok(supported_mime_types()) }));
                    uow
                })(vec![first, second]),
                failing_first,
                failing_second,
            ]),
            source,
            MockContentTypeSniffer::new(),
            MockMediaProbe::new(),
        );

        // Act
        let report = use_case
            .execute(IngestMediaCommand::new(IngestRequest::Scan))
            .await?;

        // Assert: both records are retained and both reported missing, so the scan continued.
        assert_eq!(report.missing(), 2);
        assert_eq!(report.removed(), 0);
        assert!(
            first_rolled_back.load(Ordering::SeqCst) && second_rolled_back.load(Ordering::SeqCst),
            "a failed removal must discard its unit of work"
        );
        assert!(
            !first_committed.load(Ordering::SeqCst) && !second_committed.load(Ordering::SeqCst),
            "a failed removal must store nothing"
        );
        Ok(())
    }
}

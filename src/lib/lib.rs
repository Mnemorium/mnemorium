//! The Mnemorium server library.

#![cfg_attr(
    test,
    allow(
        clippy::absolute_paths,
        clippy::missing_trait_methods,
        clippy::redundant_closure_call,
        clippy::shadow_reuse,
        clippy::shadow_unrelated,
        clippy::type_complexity,
        reason = "We are less strict about test code: an inlined arrangement block is self-contained, so it keeps a qualified path, an immediately-invoked closure, a rebound mock name and a concrete double type"
    )
)]

pub mod app;
pub(crate) mod application;
pub(crate) mod domain;
pub(crate) mod infrastructure;

#[cfg(feature = "api-docs")]
use crate::infrastructure::inbound::rest;

#[cfg(feature = "api-docs")]
pub fn openapi_json() -> anyhow::Result<String> {
    Ok(serde_json::to_string(&rest::openapi())?)
}

#[cfg(test)]
mod test_helpers {
    use std::error::Error;
    use std::future::{Future, ready};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    use axum::body::to_bytes;
    use axum::http::StatusCode;
    use axum::response::Response;
    use chrono::{NaiveDate, NaiveDateTime};
    use serde_json::Value;

    use crate::application::port::{
        MockAssetUseCaseFactory, MockIdentityUseCaseFactory, MockLibraryUseCaseFactory,
        MockUserUseCaseFactory,
    };

    use crate::domain::{NonNegativeF64, NumericID, PositiveI64};

    use crate::domain::model::{
        Configuration, DIGEST_HEX_LENGTH, Episode, EpisodeIndex, File, InstanceState,
        IntegrityHash, Movie, MusicAlbum, MusicMedium, Orientation, ProbedAudio, ProbedImage,
        ProbedVideo, ScanType, Season, SeasonIndex, Series, Video,
    };

    use crate::domain::port::{
        AssetUnitOfWork, AudioRepository, CredentialRepository, FileRepository, GalleryRepository,
        GrantRepository, IdentityUnitOfWork, ImageRepository, LibraryUnitOfWork,
        MimeTypeRepository, MockAudioRepository, MockCredentialRepository, MockFileRepository,
        MockGalleryRepository, MockGrantRepository, MockImageRepository, MockMimeTypeRepository,
        MockMovieRepository, MockMusicAlbumRepository, MockMusicGroupRepository,
        MockMusicPlaylistRepository, MockResourceRepository, MockSeriesRepository,
        MockSetupGrantRepository, MockUploadRepository, MockUserRepository, MockVideoRepository,
        MovieRepository, MusicAlbumRepository, MusicGroupRepository, MusicPlaylistRepository,
        ResourceRepository, SeriesRepository, SetupGrantRepository, UnitOfWork, UnitOfWorkError,
        UnitOfWorkFactory, UploadRepository, UserRepository, UserUnitOfWork, VideoRepository,
    };

    use crate::infrastructure::inbound::rest::{ApiErrorMessage, AppState};

    pub(crate) const DIGEST: &str =
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    pub(crate) const CHUNK_SIZE: u64 = 4;

    pub(crate) const SECRET_PASSWORD: &str = "C0rrect!Horse";

    pub(crate) const TEST_JWT_SECRET: &str =
        "0000000000000000000000000000000000000000000000000000000000000000";

    pub(crate) const TEST_PEPPER: &str =
        "1111111111111111111111111111111111111111111111111111111111111111";

    pub(crate) struct TestUnitOfWork {
        pub audios: MockAudioRepository,
        pub commit_fails: Arc<AtomicBool>,
        pub committed: Arc<AtomicBool>,
        pub credentials: MockCredentialRepository,
        pub files: MockFileRepository,
        pub galleries: MockGalleryRepository,
        pub grants: MockGrantRepository,
        pub images: MockImageRepository,
        pub mime_types: MockMimeTypeRepository,
        pub movies: MockMovieRepository,
        pub music_albums: MockMusicAlbumRepository,
        pub music_groups: MockMusicGroupRepository,
        pub music_playlists: MockMusicPlaylistRepository,
        pub resources: MockResourceRepository,
        pub rolled_back: Arc<AtomicBool>,
        pub series: MockSeriesRepository,
        pub setup_grants: MockSetupGrantRepository,
        pub uploads: MockUploadRepository,
        pub users: MockUserRepository,
        pub videos: MockVideoRepository,
    }

    impl Default for TestUnitOfWork {
        fn default() -> Self {
            Self {
                audios: MockAudioRepository::new(),
                commit_fails: Arc::new(AtomicBool::new(false)),
                committed: Arc::new(AtomicBool::new(false)),
                credentials: MockCredentialRepository::new(),
                files: MockFileRepository::new(),
                galleries: MockGalleryRepository::new(),
                grants: (move || -> crate::domain::port::MockGrantRepository {
                    let mut grants = crate::domain::port::MockGrantRepository::new();
                    grants
                        .expect_save_grant()
                        .returning(|grant| Box::pin(async move { Ok(grant) }));
                    grants
                        .expect_delete()
                        .returning(|_, _| Box::pin(async { Ok(true) }));
                    grants.expect_search().returning(|filter| {
                        let resource_id = filter.resource_id.unwrap_or_default();
                        let grant = crate::domain::model::Grant::from_stored(
                            1,
                            crate::domain::model::Principal::User(1),
                            resource_id,
                            crate::domain::model::ResourceRole::Viewer,
                            crate::domain::model::ChildKind::All,
                            crate::domain::model::GrantEffect::Allow,
                        );
                        Box::pin(async move { Ok(vec![grant]) })
                    });
                    grants
                })(),
                images: (move || -> crate::domain::port::MockImageRepository {
                    let mut images = crate::domain::port::MockImageRepository::new();
                    images.expect_search().returning(|filter| {
                        let id = filter.id.unwrap_or_default();
                        Box::pin(async move {
                            match crate::domain::model::Image::try_new(
                                id,
                                "cover.png".to_owned(),
                                10,
                                10,
                                crate::domain::model::Orientation::Square,
                                chrono::NaiveDate::default(),
                                1,
                                None,
                            ) {
                                Ok(image) => Ok(vec![image]),
                                Err(_) => Ok(Vec::new()),
                            }
                        })
                    });
                    images
                })(),
                mime_types: MockMimeTypeRepository::new(),
                movies: MockMovieRepository::new(),
                music_albums: MockMusicAlbumRepository::new(),
                music_groups: MockMusicGroupRepository::new(),
                music_playlists: MockMusicPlaylistRepository::new(),
                resources: (move || -> crate::domain::port::MockResourceRepository {
                    let mut resources = (move || -> crate::domain::port::MockResourceRepository {
                        let mut resources = crate::domain::port::MockResourceRepository::new();
                        resources.expect_search().returning(|filter, caller| {
                            let user_id = caller.id();
                            let resource = crate::domain::model::Resource::from_stored(
                                1,
                                filter
                                    .kind
                                    .unwrap_or(crate::domain::model::ResourceKind::Library),
                                filter.entity_id.unwrap_or_default(),
                                Some(user_id),
                                None,
                                crate::domain::model::Visibility::Private,
                            );
                            let grant = crate::domain::model::Grant::from_stored(
                                1,
                                crate::domain::model::Principal::User(user_id),
                                1,
                                crate::domain::model::ResourceRole::Downloader,
                                crate::domain::model::ChildKind::All,
                                crate::domain::model::GrantEffect::Allow,
                            );
                            Box::pin(async move {
                                Ok(vec![crate::domain::model::ResourceAccess::new(
                                    resource,
                                    Vec::new(),
                                    vec![grant],
                                    Vec::new(),
                                )])
                            })
                        });
                        resources
                            .expect_search_many()
                            .returning(|addresses, caller| {
                                let user_id = caller.id();
                                let found = addresses
                                    .iter()
                                    .map(|address| {
                                        let resource = crate::domain::model::Resource::from_stored(
                                            1,
                                            address.kind(),
                                            address.id(),
                                            Some(user_id),
                                            None,
                                            crate::domain::model::Visibility::Private,
                                        );
                                        let grant = crate::domain::model::Grant::from_stored(
                                            1,
                                            crate::domain::model::Principal::User(user_id),
                                            1,
                                            crate::domain::model::ResourceRole::Downloader,
                                            crate::domain::model::ChildKind::All,
                                            crate::domain::model::GrantEffect::Allow,
                                        );
                                        crate::domain::model::ResourceAccess::new(
                                            resource,
                                            Vec::new(),
                                            vec![grant],
                                            Vec::new(),
                                        )
                                    })
                                    .collect::<Vec<_>>();
                                Box::pin(async move { Ok(found) })
                            });
                        resources.expect_create().returning(|new_resource| {
                            let resource = crate::domain::model::Resource::from_stored(
                                1,
                                new_resource.kind,
                                new_resource.entity_id,
                                new_resource.owner_id,
                                None,
                                new_resource.visibility,
                            );
                            Box::pin(async move { Ok(resource) })
                        });
                        resources.expect_find().returning(|address| {
                            let resource = crate::domain::model::Resource::from_stored(
                                1,
                                address.kind(),
                                address.id(),
                                Some(1),
                                None,
                                crate::domain::model::Visibility::Private,
                            );
                            Box::pin(async move { Ok(Some(resource)) })
                        });
                        resources
                    })();
                    resources
                        .expect_delete()
                        .returning(|_| Box::pin(async { Ok(true) }));
                    resources
                        .expect_reassign_owner()
                        .returning(|_, _, _| Box::pin(async { Ok(true) }));
                    resources
                        .expect_set_visibility()
                        .returning(|_, _| Box::pin(async { Ok(true) }));
                    resources
                })(),
                rolled_back: Arc::new(AtomicBool::new(false)),
                series: MockSeriesRepository::new(),
                setup_grants: (move || -> crate::domain::port::MockSetupGrantRepository {
                    let mut grants = crate::domain::port::MockSetupGrantRepository::new();
                    grants
                        .expect_consume()
                        .returning(|_| Box::pin(async { Ok(true) }));
                    grants
                        .expect_create()
                        .returning(|grant| Box::pin(async move { Ok(grant) }));
                    grants
                        .expect_find()
                        .returning(|| Box::pin(async { Ok(None) }));
                    grants
                        .expect_save()
                        .returning(|grant| Box::pin(async move { Ok(grant) }));
                    grants
                })(),
                uploads: MockUploadRepository::new(),
                users: MockUserRepository::new(),
                videos: MockVideoRepository::new(),
            }
        }
    }

    impl TestUnitOfWork {
        #[must_use]
        pub(crate) fn with_any_caller() -> Self {
            Self {
                users: (move || -> crate::domain::port::MockUserRepository {
                    let mut users = crate::domain::port::MockUserRepository::new();
                    users.expect_search().returning(|filter| {
                        let found = filter.id.and_then(|id| {
                            let role = if id == 0 {
                                crate::domain::model::Role::Admin
                            } else {
                                crate::domain::model::Role::Standard
                            };
                            crate::domain::model::User::try_new(
                                id,
                                "caller".to_owned(),
                                None,
                                id.max(1),
                                role,
                            )
                            .ok()
                        });
                        Box::pin(async move { Ok(found.into_iter().collect()) })
                    });
                    users
                })(),
                ..Self::default()
            }
        }
    }

    impl IdentityUnitOfWork for TestUnitOfWork {
        fn credentials(&mut self) -> impl CredentialRepository + '_ {
            &mut self.credentials
        }

        fn grants(&mut self) -> impl GrantRepository + '_ {
            &mut self.grants
        }

        fn resources(&mut self) -> impl ResourceRepository + '_ {
            &mut self.resources
        }

        fn setup_grants(&mut self) -> impl SetupGrantRepository + '_ {
            &mut self.setup_grants
        }
    }

    impl UserUnitOfWork for TestUnitOfWork {
        fn users(&mut self) -> impl UserRepository + '_ {
            &mut self.users
        }
    }

    impl LibraryUnitOfWork for TestUnitOfWork {
        fn audios(&mut self) -> impl AudioRepository + '_ {
            &mut self.audios
        }

        fn galleries(&mut self) -> impl GalleryRepository + '_ {
            &mut self.galleries
        }

        fn images(&mut self) -> impl ImageRepository + '_ {
            &mut self.images
        }

        fn movies(&mut self) -> impl MovieRepository + '_ {
            &mut self.movies
        }

        fn music_albums(&mut self) -> impl MusicAlbumRepository + '_ {
            &mut self.music_albums
        }

        fn music_groups(&mut self) -> impl MusicGroupRepository + '_ {
            &mut self.music_groups
        }

        fn music_playlists(&mut self) -> impl MusicPlaylistRepository + '_ {
            &mut self.music_playlists
        }

        fn series(&mut self) -> impl SeriesRepository + '_ {
            &mut self.series
        }

        fn videos(&mut self) -> impl VideoRepository + '_ {
            &mut self.videos
        }
    }

    impl AssetUnitOfWork for TestUnitOfWork {
        fn files(&mut self) -> impl FileRepository + '_ {
            &mut self.files
        }

        fn mime_types(&mut self) -> impl MimeTypeRepository + '_ {
            &mut self.mime_types
        }

        fn uploads(&mut self) -> impl UploadRepository + '_ {
            &mut self.uploads
        }
    }

    impl UnitOfWork for TestUnitOfWork {
        fn commit(self) -> impl Future<Output = Result<(), UnitOfWorkError>> + Send {
            self.committed.store(true, Ordering::SeqCst);
            if self.commit_fails.load(Ordering::SeqCst) {
                return ready(Err(UnitOfWorkError::OperationFailed));
            }
            ready(Ok(()))
        }

        fn rollback(self) -> impl Future<Output = Result<(), UnitOfWorkError>> + Send {
            self.rolled_back.store(true, Ordering::SeqCst);
            ready(Ok(()))
        }
    }

    type UnitOfWorkQueue = Mutex<Vec<TestUnitOfWork>>;

    pub(crate) struct TestUnitOfWorkFactory {
        pub unit_of_works: UnitOfWorkQueue,
    }

    impl TestUnitOfWorkFactory {
        #[must_use]
        pub(crate) fn new(unit_of_work: TestUow) -> Self {
            Self {
                unit_of_works: Mutex::new(vec![unit_of_work]),
            }
        }

        fn take(&self) -> Option<TestUnitOfWork> {
            match self.unit_of_works.lock() {
                Ok(mut guard) if !guard.is_empty() => Some(guard.remove(0)),
                Ok(_) => None,
                Err(poisoned) => {
                    let mut guard = poisoned.into_inner();
                    if guard.is_empty() {
                        None
                    } else {
                        Some(guard.remove(0))
                    }
                }
            }
        }
    }

    impl UnitOfWorkFactory for TestUnitOfWorkFactory {
        type Uow = TestUnitOfWork;

        fn begin(&self) -> impl Future<Output = Result<Self::Uow, UnitOfWorkError>> + Send {
            ready(self.take().ok_or(UnitOfWorkError::OperationFailed))
        }

        fn begin_write(&self) -> impl Future<Output = Result<Self::Uow, UnitOfWorkError>> + Send {
            self.begin()
        }
    }

    pub(crate) type TestUow = TestUnitOfWork;

    pub(crate) type TestFactory = TestUnitOfWorkFactory;

    pub(crate) struct AssetFactoryHarness {
        pub commit_fails: Arc<AtomicBool>,
        pub committed: Arc<AtomicBool>,
        pub factory: Arc<TestFactory>,
        pub rolled_back: Arc<AtomicBool>,
    }

    impl AssetFactoryHarness {
        #[must_use]
        pub(crate) fn new(unit_of_work: TestUow) -> Self {
            let committed = Arc::clone(&unit_of_work.committed);
            let commit_fails = Arc::clone(&unit_of_work.commit_fails);
            let rolled_back = Arc::clone(&unit_of_work.rolled_back);
            Self {
                committed,
                commit_fails,
                factory: Arc::new(TestFactory::new(unit_of_work)),
                rolled_back,
            }
        }
    }

    pub(crate) struct GalleryFactoryHarness {
        pub commit_fails: Arc<AtomicBool>,
        pub committed: Arc<AtomicBool>,
        pub factory: Arc<TestFactory>,
        pub rolled_back: Arc<AtomicBool>,
    }

    impl GalleryFactoryHarness {
        #[must_use]
        pub(crate) fn new(unit_of_work: TestUow) -> Self {
            let committed = Arc::clone(&unit_of_work.committed);
            let commit_fails = Arc::clone(&unit_of_work.commit_fails);
            let rolled_back = Arc::clone(&unit_of_work.rolled_back);
            Self {
                committed,
                commit_fails,
                factory: Arc::new(TestFactory::new(unit_of_work)),
                rolled_back,
            }
        }

        #[must_use]
        pub(crate) fn with_unknown_images(self) -> Self {
            if let Ok(mut queue) = self.factory.unit_of_works.lock() {
                for unit_of_work in queue.iter_mut() {
                    let mut images = crate::domain::port::MockImageRepository::new();
                    images
                        .expect_search()
                        .returning(|_| Box::pin(async { Ok(Vec::new()) }));
                    unit_of_work.images = images;
                }
            }
            self
        }
    }

    pub(crate) fn instance_state() -> Result<InstanceState, Box<dyn Error>> {
        Ok(InstanceState::try_new(
            0,
            TEST_PEPPER.to_owned(),
            TEST_JWT_SECRET.to_owned(),
        )?)
    }

    pub(crate) fn app_state() -> Result<AppState, Box<dyn Error>> {
        Ok(AppState::new(
            Arc::new(MockAssetUseCaseFactory::new()),
            Arc::new(Configuration::default()),
            Arc::new(MockIdentityUseCaseFactory::new()),
            Arc::new(instance_state()?),
            Arc::new(MockLibraryUseCaseFactory::new()),
            Arc::new(MockUserUseCaseFactory::new()),
        ))
    }

    #[must_use]
    pub(crate) fn error_message_of(response: &Response) -> Option<String> {
        response
            .extensions()
            .get::<ApiErrorMessage>()
            .map(|message| message.0.clone())
    }

    #[must_use]
    pub(crate) fn album_release_date() -> NaiveDate {
        NaiveDate::from_ymd_opt(1959, 8, 17).unwrap_or_default()
    }

    #[must_use]
    pub(crate) fn video_date() -> NaiveDate {
        NaiveDate::from_ymd_opt(1990, 4, 8).unwrap_or_default()
    }

    pub(crate) fn sample_file(
        id: NumericID,
        owner_id: NumericID,
        mime_type_id: &str,
    ) -> Result<File, Box<dyn Error>> {
        Ok(File::try_new(
            id,
            format!("{id}"),
            owner_id,
            false,
            mime_type_id.to_owned(),
            NaiveDate::default(),
            10,
            NaiveDateTime::default(),
            None,
            None,
        )?)
    }

    pub(crate) fn sample_video(
        video_id: NumericID,
        file_id: NumericID,
    ) -> Result<Video, Box<dyn Error>> {
        Ok(Video::try_new(
            video_id,
            1000.0,
            "H264".to_owned(),
            30,
            1920,
            1080,
            "YCbCr".to_owned(),
            ScanType::Progressive,
            file_id,
            None,
        )?)
    }

    pub(crate) fn sample_movie(id: NumericID) -> Result<Movie, Box<dyn Error>> {
        Ok(Movie::try_new(
            id,
            format!("Movie {id}"),
            "A plot".to_owned(),
            Some("US".to_owned()),
            Some(video_date()),
            vec!["DRAMA".to_owned()],
            None,
            sample_video(id, id)?,
        )?)
    }

    pub(crate) fn sample_album(
        id: NumericID,
        mediums: Vec<MusicMedium>,
    ) -> Result<MusicAlbum, Box<dyn Error>> {
        Ok(MusicAlbum::try_new(
            id,
            format!("Album {id}"),
            Some(album_release_date()),
            None,
            Vec::new(),
            0,
            None,
            None,
            mediums,
        )?)
    }

    pub(crate) fn sample_series(
        id: NumericID,
        seasons: Vec<Season>,
    ) -> Result<Series, Box<dyn Error>> {
        Ok(Series::try_new(
            id,
            format!("Series {id}"),
            "A plot".to_owned(),
            Some("US".to_owned()),
            Some(video_date()),
            vec!["DRAMA".to_owned()],
            None,
            seasons,
        )?)
    }

    #[must_use]
    pub(crate) fn sample_season(season_index: u32, episodes: Vec<Episode>) -> Season {
        Season::new(SeasonIndex::new(season_index), None, None, episodes)
    }

    pub(crate) fn sample_episode(
        episode_index: u32,
        video_id: NumericID,
    ) -> Result<Episode, Box<dyn Error>> {
        Ok(Episode::try_new(
            EpisodeIndex::new(episode_index),
            format!("Episode {episode_index}"),
            "A plot".to_owned(),
            Some(video_date()),
            sample_video(video_id, video_id)?,
        )?)
    }

    pub(crate) async fn into_status_and_body(
        response: Response,
    ) -> Result<(StatusCode, Value), Box<dyn Error>> {
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await?;
        Ok((status, serde_json::from_slice(&bytes)?))
    }

    #[must_use]
    pub(crate) fn positive_i64(value: i64) -> PositiveI64 {
        let Ok(scalar) = PositiveI64::try_new(value) else {
            unreachable!("the fixtures pass only values that satisfy the scalar's invariant");
        };
        scalar
    }

    #[must_use]
    pub(crate) fn non_negative_f64(value: f64) -> NonNegativeF64 {
        let Ok(scalar) = NonNegativeF64::try_new(value) else {
            unreachable!("the fixtures pass only values that satisfy the scalar's invariant");
        };
        scalar
    }

    #[must_use]
    pub(crate) fn hash(digest: &str) -> IntegrityHash<DIGEST_HEX_LENGTH> {
        let Ok(hash) = IntegrityHash::try_new(digest.to_owned()) else {
            unreachable!("the fixtures pass only valid 64-character hexadecimal digests");
        };
        hash
    }

    #[must_use]
    pub(crate) fn probed_image() -> ProbedImage {
        ProbedImage {
            height_px: positive_i64(480),
            orientation: Orientation::Landscape,
            width_px: positive_i64(640),
        }
    }

    #[must_use]
    pub(crate) fn probed_video() -> ProbedVideo {
        ProbedVideo {
            codec: "h264".to_owned(),
            color_id: "YCbCr".to_owned(),
            duration_ms: non_negative_f64(1_000.0f64),
            frame_count: positive_i64(30),
            height: positive_i64(480),
            scan_type: ScanType::Progressive,
            width: positive_i64(640),
        }
    }

    #[must_use]
    pub(crate) fn probed_audio() -> ProbedAudio {
        ProbedAudio {
            bit_depth: Some(16),
            block_size: Some(1_152),
            codec: "mp3".to_owned(),
            duration_ms: Some(non_negative_f64(1_000.0f64)),
            sample_rate_hz: Some(non_negative_f64(44_100.0f64)),
        }
    }

    #[must_use]
    pub(crate) fn probed_audio_without_measurements() -> ProbedAudio {
        ProbedAudio {
            bit_depth: None,
            block_size: None,
            codec: "mp3".to_owned(),
            duration_ms: Some(non_negative_f64(1_000.0f64)),
            sample_rate_hz: Some(non_negative_f64(44_100.0f64)),
        }
    }
}

//! The `Configuration` model.

#[cfg(feature = "test-seed")]
use serde::de::Error as SerdeError;
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::net::IpAddr;
use std::str::FromStr as _;

pub(crate) const DEFAULT_CHUNK_SIZE_BYTES: u64 = 5_242_880;

const DEFAULT_EXPIRY_SECONDS: u64 = 86_400;

const DEFAULT_MAX_FILE_SIZE_BYTES: u64 = 107_374_182_400;

const DEFAULT_REAP_INTERVAL_SECONDS: u64 = 900;

const DEFAULT_REAP_BATCH_LENGTH: usize = 100;

const MAX_REAP_INTERVAL_SECONDS: u64 = 86_400;

const SECURITY_TARGET: &str = "security";

const DEFAULT_LOG_LEVEL: &str = "debug,sqlx=warn";

const DEFAULT_LOG_ANSI: bool = false;

const DEFAULT_LOG_MAX_FILES: u32 = 7;

const DEFAULT_LOG_ROTATION: Rotation = Rotation::Daily;

const DEFAULT_MEDIA_ROOT_WAIT_SECONDS: u64 = 30;

const MAX_MEDIA_ROOT_WAIT_SECONDS: u64 = 86_400;

const DEFAULT_JWT_TTL_SECONDS: u64 = 3600;

const DEFAULT_ROOT_ADMIN_SETUP_TTL_SECONDS: u64 = 1800;

const MIN_ROOT_ADMIN_SETUP_TTL_SECONDS: u64 = 1;

const MAX_ROOT_ADMIN_SETUP_TTL_SECONDS: u64 = 86_400;

const DEFAULT_SQLITE3_MAX_CONNECTIONS: u32 = 8;

const DEFAULT_BURST: u32 = 5;

const DEFAULT_CLIENT_IP_HEADER: ClientIpHeader = ClientIpHeader::XForwardedFor;

const DEFAULT_PERIOD_SECONDS: u64 = 12;

const TRUSTED_PROXIES_SEPARATOR: char = ',';

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub(crate) enum ProviderId {
    MusicBrainz,
    Omdb,
    Tmdb,
}

impl ProviderId {
    #[must_use]
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::MusicBrainz => "musicbrainz",
            Self::Omdb => "omdb",
            Self::Tmdb => "tmdb",
        }
    }

    #[must_use]
    pub(crate) fn parse(value: &str) -> Option<Self> {
        let normalized = value.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "musicbrainz" => Some(Self::MusicBrainz),
            "omdb" => Some(Self::Omdb),
            "tmdb" => Some(Self::Tmdb),
            _ => None,
        }
    }

    #[must_use]
    pub(crate) fn serves_music(self) -> bool {
        match self {
            Self::MusicBrainz => true,
            Self::Omdb | Self::Tmdb => false,
        }
    }

    #[must_use]
    pub(crate) fn serves_video(self) -> bool {
        match self {
            Self::MusicBrainz => false,
            Self::Omdb | Self::Tmdb => true,
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum AssetError {
    #[error("asset upload chunk_size_bytes must be greater than zero")]
    ChunkSizeZero,
    #[error("asset upload expiry_seconds must be greater than zero")]
    ExpiryZero,
    #[error("asset upload max_file_size_bytes must fit in a signed 64-bit integer")]
    MaxFileSizeTooLarge,
    #[error("asset upload max_file_size_bytes must be greater than zero")]
    MaxFileSizeZero,
    #[error("asset upload reap_batch_size must be greater than zero")]
    ReapBatchSizeZero,
    #[error("asset upload reap_interval_seconds must be between 1 and 86400")]
    ReapIntervalOutOfRange,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub(crate) struct AssetUpload {
    chunk_size_bytes: u64,
    expiry_seconds: u64,
    max_file_size_bytes: u64,
    reap_batch_size: usize,
    reap_interval_seconds: u64,
}

impl AssetUpload {
    #[must_use]
    pub(crate) fn chunk_size_bytes(&self) -> u64 {
        self.chunk_size_bytes
    }

    #[must_use]
    pub(crate) fn expiry_seconds(&self) -> u64 {
        self.expiry_seconds
    }

    #[must_use]
    pub(crate) fn max_file_size_bytes(&self) -> u64 {
        self.max_file_size_bytes
    }

    #[must_use]
    pub(crate) fn reap_batch_size(&self) -> usize {
        self.reap_batch_size
    }

    #[must_use]
    pub(crate) fn reap_interval_seconds(&self) -> u64 {
        self.reap_interval_seconds
    }

    pub(crate) fn try_new(
        chunk_size_bytes: u64,
        expiry_seconds: u64,
        max_file_size_bytes: u64,
        reap_batch_size: usize,
        reap_interval_seconds: u64,
    ) -> Result<Self, AssetError> {
        if chunk_size_bytes == 0 {
            return Err(AssetError::ChunkSizeZero);
        }
        if expiry_seconds == 0 {
            return Err(AssetError::ExpiryZero);
        }
        if max_file_size_bytes == 0 {
            return Err(AssetError::MaxFileSizeZero);
        }
        if max_file_size_bytes > i64::MAX as u64 {
            return Err(AssetError::MaxFileSizeTooLarge);
        }
        if reap_batch_size == 0 {
            return Err(AssetError::ReapBatchSizeZero);
        }
        if reap_interval_seconds == 0 || reap_interval_seconds > MAX_REAP_INTERVAL_SECONDS {
            return Err(AssetError::ReapIntervalOutOfRange);
        }
        Ok(Self {
            chunk_size_bytes,
            expiry_seconds,
            max_file_size_bytes,
            reap_batch_size,
            reap_interval_seconds,
        })
    }
}

impl Default for AssetUpload {
    fn default() -> Self {
        Self {
            chunk_size_bytes: DEFAULT_CHUNK_SIZE_BYTES,
            expiry_seconds: DEFAULT_EXPIRY_SECONDS,
            max_file_size_bytes: DEFAULT_MAX_FILE_SIZE_BYTES,
            reap_batch_size: DEFAULT_REAP_BATCH_LENGTH,
            reap_interval_seconds: DEFAULT_REAP_INTERVAL_SECONDS,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub(crate) struct Asset {
    upload: AssetUpload,
}

impl Asset {
    #[must_use]
    pub(crate) fn new(upload: AssetUpload) -> Self {
        Self { upload }
    }

    #[must_use]
    pub(crate) fn upload(&self) -> &AssetUpload {
        &self.upload
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum LoggingError {
    #[error("logging level must not disable logging")]
    DisablesLogging,
    #[error("logging level must not be empty")]
    EmptyFilter,
    #[error("logging level must not target the reserved security target")]
    TargetsSecurity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub(crate) enum Rotation {
    Daily,
    Hourly,
    Minutely,
    Never,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub(crate) struct Logging {
    ansi: bool,
    level: String,
    max_files: u32,
    rotation: Rotation,
}

impl Default for Logging {
    fn default() -> Self {
        Self {
            ansi: DEFAULT_LOG_ANSI,
            level: DEFAULT_LOG_LEVEL.to_owned(),
            max_files: DEFAULT_LOG_MAX_FILES,
            rotation: DEFAULT_LOG_ROTATION,
        }
    }
}

impl Logging {
    #[must_use]
    pub(crate) fn ansi(&self) -> bool {
        self.ansi
    }

    #[must_use]
    pub(crate) fn level(&self) -> &str {
        &self.level
    }

    #[must_use]
    pub(crate) fn max_files(&self) -> u32 {
        self.max_files
    }

    #[must_use]
    pub(crate) fn rotation(&self) -> Rotation {
        self.rotation
    }

    pub(crate) fn try_new(
        ansi: bool,
        level: String,
        max_files: u32,
        rotation: Rotation,
    ) -> Result<Self, LoggingError> {
        if level.is_empty() {
            return Err(LoggingError::EmptyFilter);
        }
        let directives = level.trim();
        if matches!(directives.to_ascii_lowercase().as_str(), "off" | "none") {
            return Err(LoggingError::DisablesLogging);
        }
        if directives
            .split(',')
            .any(|directive| directive.trim().starts_with(SECURITY_TARGET))
        {
            return Err(LoggingError::TargetsSecurity);
        }
        Ok(Self {
            ansi,
            level,
            max_files,
            rotation,
        })
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum Sqlite3Error {
    #[error("sqlite3 max_connections must be greater than zero")]
    InvalidMaxConnections,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub(crate) struct Sqlite3 {
    max_connections: u32,
}

impl Sqlite3 {
    #[must_use]
    pub(crate) fn max_connections(&self) -> u32 {
        self.max_connections
    }

    pub(crate) fn try_new(max_connections: u32) -> Result<Self, Sqlite3Error> {
        if max_connections == 0 {
            return Err(Sqlite3Error::InvalidMaxConnections);
        }
        Ok(Self { max_connections })
    }
}

impl Default for Sqlite3 {
    fn default() -> Self {
        Self {
            max_connections: DEFAULT_SQLITE3_MAX_CONNECTIONS,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub(crate) struct Persistence {
    sqlite3: Sqlite3,
}

impl Persistence {
    #[must_use]
    pub(crate) fn new(sqlite3: Sqlite3) -> Self {
        Self { sqlite3 }
    }

    #[must_use]
    pub(crate) fn sqlite3(&self) -> &Sqlite3 {
        &self.sqlite3
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum JwtError {
    #[error("jwt ttl must be greater than zero")]
    InvalidTtl,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub(crate) struct Jwt {
    ttl: u64,
}

impl Default for Jwt {
    fn default() -> Self {
        Self {
            ttl: DEFAULT_JWT_TTL_SECONDS,
        }
    }
}

impl Jwt {
    pub(crate) fn try_new(ttl: u64) -> Result<Self, JwtError> {
        if ttl == 0 {
            return Err(JwtError::InvalidTtl);
        }
        Ok(Self { ttl })
    }

    #[must_use]
    pub(crate) fn ttl(&self) -> u64 {
        self.ttl
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum RateLimitError {
    #[error("rate limit trusted proxy must be a valid IP address")]
    MalformedTrustedProxy,
    #[error("rate limit client ip header must be one of x-forwarded-for, x-real-ip, forwarded")]
    UnsupportedClientIpHeader,
    #[error("rate limit burst size must be greater than zero")]
    ZeroBurstSize,
    #[error("rate limit period must be greater than zero")]
    ZeroPeriodSeconds,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub(crate) enum ClientIpHeader {
    Forwarded,
    XForwardedFor,
    XRealIp,
}

impl ClientIpHeader {
    #[must_use]
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Forwarded => "forwarded",
            Self::XForwardedFor => "x-forwarded-for",
            Self::XRealIp => "x-real-ip",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, RateLimitError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "forwarded" => Ok(Self::Forwarded),
            "x-forwarded-for" => Ok(Self::XForwardedFor),
            "x-real-ip" => Ok(Self::XRealIp),
            _ => Err(RateLimitError::UnsupportedClientIpHeader),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(into = "RateLimitConfig")]
#[non_exhaustive]
pub(crate) struct RateLimit {
    burst_size: u32,
    client_ip_header: ClientIpHeader,
    period_seconds: u64,
    trusted_proxies: Vec<IpAddr>,
}

#[derive(serde::Serialize)]
struct RateLimitConfig {
    burst_size: u32,
    client_ip_header: String,
    period_seconds: u64,
    trusted_proxies: String,
}

impl From<&RateLimit> for RateLimitConfig {
    fn from(rate_limit: &RateLimit) -> Self {
        Self {
            burst_size: rate_limit.burst_size,
            client_ip_header: rate_limit.client_ip_header.as_str().to_owned(),
            period_seconds: rate_limit.period_seconds,
            trusted_proxies: rate_limit
                .trusted_proxies
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<String>>()
                .join(&TRUSTED_PROXIES_SEPARATOR.to_string()),
        }
    }
}

impl From<RateLimit> for RateLimitConfig {
    fn from(rate_limit: RateLimit) -> Self {
        Self::from(&rate_limit)
    }
}

impl Default for RateLimit {
    fn default() -> Self {
        Self {
            burst_size: DEFAULT_BURST,
            client_ip_header: DEFAULT_CLIENT_IP_HEADER,
            period_seconds: DEFAULT_PERIOD_SECONDS,
            trusted_proxies: Vec::new(),
        }
    }
}

impl RateLimit {
    #[must_use]
    pub(crate) fn burst_size(&self) -> u32 {
        self.burst_size
    }

    #[must_use]
    pub(crate) fn client_ip_header(&self) -> ClientIpHeader {
        self.client_ip_header
    }

    #[must_use]
    pub(crate) fn period_seconds(&self) -> u64 {
        self.period_seconds
    }

    #[must_use]
    pub(crate) fn trusted_proxies(&self) -> &[IpAddr] {
        &self.trusted_proxies
    }

    pub(crate) fn try_new(
        burst_size: u32,
        client_ip_header: ClientIpHeader,
        period_seconds: u64,
        trusted_proxies: Vec<IpAddr>,
    ) -> Result<Self, RateLimitError> {
        if burst_size == 0 {
            return Err(RateLimitError::ZeroBurstSize);
        }
        if period_seconds == 0 {
            return Err(RateLimitError::ZeroPeriodSeconds);
        }
        Ok(Self {
            burst_size,
            client_ip_header,
            period_seconds,
            trusted_proxies,
        })
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum RootAdminSetupError {
    #[error(
        "security.root_admin_setup.ttl_seconds must be between {MIN_ROOT_ADMIN_SETUP_TTL_SECONDS} and {MAX_ROOT_ADMIN_SETUP_TTL_SECONDS}"
    )]
    InvalidTtlSeconds,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub(crate) struct RootAdminSetup {
    reveal: bool,
    ttl_seconds: u64,
}

impl Default for RootAdminSetup {
    fn default() -> Self {
        Self {
            reveal: true,
            ttl_seconds: DEFAULT_ROOT_ADMIN_SETUP_TTL_SECONDS,
        }
    }
}

impl RootAdminSetup {
    #[must_use]
    pub(crate) fn reveal(&self) -> bool {
        self.reveal
    }

    pub(crate) fn try_new(reveal: bool, ttl_seconds: u64) -> Result<Self, RootAdminSetupError> {
        if !(MIN_ROOT_ADMIN_SETUP_TTL_SECONDS..=MAX_ROOT_ADMIN_SETUP_TTL_SECONDS)
            .contains(&ttl_seconds)
        {
            return Err(RootAdminSetupError::InvalidTtlSeconds);
        }
        Ok(Self {
            reveal,
            ttl_seconds,
        })
    }

    #[must_use]
    pub(crate) fn ttl_seconds(&self) -> u64 {
        self.ttl_seconds
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub(crate) struct Security {
    jwt: Jwt,
    rate_limit: RateLimit,
    root_admin_setup: RootAdminSetup,
}

impl Security {
    #[must_use]
    pub(crate) fn jwt(&self) -> &Jwt {
        &self.jwt
    }

    #[must_use]
    pub(crate) fn new(jwt: Jwt, rate_limit: RateLimit, root_admin_setup: RootAdminSetup) -> Self {
        Self {
            jwt,
            rate_limit,
            root_admin_setup,
        }
    }

    #[must_use]
    pub(crate) fn rate_limit(&self) -> &RateLimit {
        &self.rate_limit
    }

    #[must_use]
    pub(crate) fn root_admin_setup(&self) -> &RootAdminSetup {
        &self.root_admin_setup
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum VideoProvidersError {
    #[error("library.metadata.video.providers api_key must not be empty")]
    ApiKeyEmpty,
    #[error("library.metadata.video.providers index must be unique")]
    DuplicateIndex,
    #[error("library.metadata.video.providers name must be unique")]
    DuplicateProvider,
    #[error("library.metadata.video.providers index must be greater than zero")]
    InvalidIndex,
    #[error("library.metadata.video.providers name must be a supported provider")]
    UnknownProvider,
    #[error("library.metadata.video.providers name must be a video provider")]
    UnsupportedProvider,
}

#[derive(Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(transparent)]
#[non_exhaustive]
pub(crate) struct ApiKey(String);

impl ApiKey {
    #[must_use]
    pub(crate) fn expose(&self) -> &str {
        &self.0
    }

    #[must_use]
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    #[must_use]
    pub(crate) fn new(value: String) -> Self {
        Self(value)
    }
}

impl Debug for ApiKey {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str("ApiKey(**)")
    }
}

#[derive(Clone, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub(crate) struct VideoProvider {
    #[serde(skip_serializing)]
    api_key: ApiKey,
    index: u32,
    name: ProviderId,
}

impl VideoProvider {
    #[must_use]
    pub(crate) fn api_key(&self) -> &ApiKey {
        &self.api_key
    }

    #[must_use]
    pub(crate) fn index(&self) -> u32 {
        self.index
    }

    #[must_use]
    pub(crate) fn name(&self) -> ProviderId {
        self.name
    }

    pub(crate) fn try_new(
        name: &str,
        index: u32,
        api_key: String,
    ) -> Result<Self, VideoProvidersError> {
        let provider = ProviderId::parse(name).ok_or(VideoProvidersError::UnknownProvider)?;
        if provider.serves_music() {
            return Err(VideoProvidersError::UnsupportedProvider);
        }
        if index == 0 {
            return Err(VideoProvidersError::InvalidIndex);
        }
        let key = ApiKey::new(api_key);
        if key.is_empty() {
            return Err(VideoProvidersError::ApiKeyEmpty);
        }
        Ok(Self {
            api_key: key,
            index,
            name: provider,
        })
    }
}

impl Debug for VideoProvider {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("VideoProvider")
            .field("api_key", &"**")
            .field("index", &self.index)
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub(crate) struct VideoProviders {
    providers: Vec<VideoProvider>,
}

impl VideoProviders {
    #[must_use]
    pub(crate) fn providers(&self) -> &[VideoProvider] {
        &self.providers
    }

    pub(crate) fn try_new(providers: Vec<VideoProvider>) -> Result<Self, VideoProvidersError> {
        let mut indices: Vec<u32> = Vec::with_capacity(providers.len());
        let mut names: Vec<ProviderId> = Vec::with_capacity(providers.len());
        for provider in &providers {
            if indices.contains(&provider.index()) {
                return Err(VideoProvidersError::DuplicateIndex);
            }
            if names.contains(&provider.name()) {
                return Err(VideoProvidersError::DuplicateProvider);
            }
            indices.push(provider.index());
            names.push(provider.name());
        }
        let mut sorted = providers;
        sorted.sort_by_key(VideoProvider::index);
        Ok(Self { providers: sorted })
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum MusicProvidersError {
    #[error("library.metadata.music.providers index must be unique")]
    DuplicateIndex,
    #[error("library.metadata.music.providers name must be unique")]
    DuplicateProvider,
    #[error("library.metadata.music.providers index must be greater than zero")]
    InvalidIndex,
    #[error("library.metadata.music.providers name must be a supported provider")]
    UnknownProvider,
    #[error("library.metadata.music.providers name must be a music provider")]
    UnsupportedProvider,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub(crate) struct MusicProvider {
    index: u32,
    name: ProviderId,
}

impl MusicProvider {
    #[must_use]
    pub(crate) fn index(&self) -> u32 {
        self.index
    }

    #[must_use]
    pub(crate) fn name(&self) -> ProviderId {
        self.name
    }

    pub(crate) fn try_new(name: &str, index: u32) -> Result<Self, MusicProvidersError> {
        let provider = ProviderId::parse(name).ok_or(MusicProvidersError::UnknownProvider)?;
        if !provider.serves_music() {
            return Err(MusicProvidersError::UnsupportedProvider);
        }
        if index == 0 {
            return Err(MusicProvidersError::InvalidIndex);
        }
        Ok(Self {
            index,
            name: provider,
        })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub(crate) struct MusicProviders {
    providers: Vec<MusicProvider>,
}

impl MusicProviders {
    #[must_use]
    pub(crate) fn providers(&self) -> &[MusicProvider] {
        &self.providers
    }

    pub(crate) fn try_new(providers: Vec<MusicProvider>) -> Result<Self, MusicProvidersError> {
        let mut indices: Vec<u32> = Vec::with_capacity(providers.len());
        let mut names: Vec<ProviderId> = Vec::with_capacity(providers.len());
        for provider in &providers {
            if indices.contains(&provider.index()) {
                return Err(MusicProvidersError::DuplicateIndex);
            }
            if names.contains(&provider.name()) {
                return Err(MusicProvidersError::DuplicateProvider);
            }
            indices.push(provider.index());
            names.push(provider.name());
        }
        let mut sorted = providers;
        sorted.sort_by_key(MusicProvider::index);
        Ok(Self { providers: sorted })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub(crate) struct LibraryMetadata {
    music: MusicProviders,
    video: VideoProviders,
}

impl LibraryMetadata {
    #[must_use]
    pub(crate) fn music(&self) -> &MusicProviders {
        &self.music
    }

    #[must_use]
    pub(crate) fn new(music: MusicProviders, video: VideoProviders) -> Self {
        Self { music, video }
    }

    #[must_use]
    pub(crate) fn video(&self) -> &VideoProviders {
        &self.video
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum LibraryStartupError {
    #[error("library startup media_root_wait_seconds must be at most 86400")]
    MediaRootWaitOutOfRange,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub(crate) struct LibraryStartup {
    fail_without_media_root: bool,
    media_root_wait_seconds: u64,
}

impl Default for LibraryStartup {
    fn default() -> Self {
        Self {
            fail_without_media_root: false,
            media_root_wait_seconds: DEFAULT_MEDIA_ROOT_WAIT_SECONDS,
        }
    }
}

impl LibraryStartup {
    #[must_use]
    pub(crate) fn fail_without_media_root(&self) -> bool {
        self.fail_without_media_root
    }

    #[must_use]
    pub(crate) fn media_root_wait_seconds(&self) -> u64 {
        self.media_root_wait_seconds
    }

    pub(crate) fn try_new(
        media_root_wait_seconds: u64,
        fail_without_media_root: bool,
    ) -> Result<Self, LibraryStartupError> {
        if media_root_wait_seconds > MAX_MEDIA_ROOT_WAIT_SECONDS {
            return Err(LibraryStartupError::MediaRootWaitOutOfRange);
        }
        Ok(Self {
            fail_without_media_root,
            media_root_wait_seconds,
        })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub(crate) struct Library {
    metadata: LibraryMetadata,
    startup: LibraryStartup,
}

impl Library {
    #[must_use]
    pub(crate) fn metadata(&self) -> &LibraryMetadata {
        &self.metadata
    }

    #[must_use]
    pub(crate) fn new(metadata: LibraryMetadata, startup: LibraryStartup) -> Self {
        Self { metadata, startup }
    }

    #[must_use]
    pub(crate) fn startup(&self) -> &LibraryStartup {
        &self.startup
    }
}

#[cfg(feature = "test-seed")]
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum SeedError {
    #[error("seed.profile must name a supported seed profile")]
    UnknownProfile,
}

#[cfg(feature = "test-seed")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub(crate) enum SeedProfile {
    Api,
    Perf,
    System,
}

#[cfg(feature = "test-seed")]
impl SeedProfile {
    pub(crate) fn parse(value: &str) -> Result<Self, SeedError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "api" => Ok(Self::Api),
            "perf" => Ok(Self::Perf),
            "system" => Ok(Self::System),
            _ => Err(SeedError::UnknownProfile),
        }
    }
}

#[cfg(feature = "test-seed")]
impl<'de> serde::Deserialize<'de> for SeedProfile {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <String as serde::Deserialize>::deserialize(deserializer)?;
        Self::parse(&value).map_err(SerdeError::custom)
    }

    fn deserialize_in_place<D>(deserializer: D, place: &mut Self) -> Result<(), D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        *place = <Self as serde::Deserialize>::deserialize(deserializer)?;
        Ok(())
    }
}

#[cfg(feature = "test-seed")]
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub(crate) struct Seed {
    profile: Option<SeedProfile>,
}

#[cfg(feature = "test-seed")]
impl Seed {
    #[must_use]
    pub(crate) fn new(profile: Option<SeedProfile>) -> Self {
        Self { profile }
    }

    #[must_use]
    pub(crate) fn profile(&self) -> Option<SeedProfile> {
        self.profile
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub(crate) struct Configuration {
    asset: Asset,
    library: Library,
    logging: Logging,
    persistence: Persistence,
    security: Security,
    #[cfg(feature = "test-seed")]
    #[serde(skip)]
    seed: Seed,
}

impl Configuration {
    #[must_use]
    pub(crate) fn asset(&self) -> &Asset {
        &self.asset
    }

    #[must_use]
    pub(crate) fn library(&self) -> &Library {
        &self.library
    }

    #[must_use]
    pub(crate) fn logging(&self) -> &Logging {
        &self.logging
    }

    #[must_use]
    pub(crate) fn new(
        persistence: Persistence,
        security: Security,
        logging: Logging,
        asset: Asset,
        library: Library,
    ) -> Self {
        Self {
            asset,
            library,
            logging,
            persistence,
            security,
            #[cfg(feature = "test-seed")]
            seed: Seed::default(),
        }
    }

    #[must_use]
    pub(crate) fn persistence(&self) -> &Persistence {
        &self.persistence
    }

    #[must_use]
    pub(crate) fn security(&self) -> &Security {
        &self.security
    }

    #[cfg(feature = "test-seed")]
    #[must_use]
    pub(crate) fn seed(&self) -> &Seed {
        &self.seed
    }

    #[cfg(feature = "test-seed")]
    #[must_use]
    pub(crate) fn with_seed(mut self, seed: Seed) -> Self {
        self.seed = seed;
        self
    }
}

pub(crate) fn parse_trusted_proxies(value: &str) -> Result<Vec<IpAddr>, RateLimitError> {
    value
        .split(TRUSTED_PROXIES_SEPARATOR)
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(|entry| IpAddr::from_str(entry).map_err(|_| RateLimitError::MalformedTrustedProxy))
        .collect()
}

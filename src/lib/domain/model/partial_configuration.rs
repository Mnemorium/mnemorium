//! One configuration layer, before the defaults are filled in.
//!
//! A [`PartialConfiguration`] mirrors [`Configuration`](super::configuration::Configuration)
//! with every leaf optional: a leaf that is `None` keeps the value of the layer
//! below, and a leaf that is `Some` overrides it. Both configuration loaders
//! produce this one document — the file loader from `config.yaml`, the
//! environment loader from the `MNEMORIUM_*` variables — and the load
//! configuration use case merges it over the layer below, so no adapter owns a
//! merge of its own.
//!
//! The fields are public because this is the document an adapter deserializes
//! into and the use case reads to merge, not a value object with an invariant:
//! validation stays in the domain constructors the merge calls.
//!
//! [`Configuration`]: super::configuration::Configuration

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialConfiguration {
    pub asset: PartialAsset,
    pub library: PartialLibrary,
    pub logging: PartialLogging,
    pub persistence: PartialPersistence,
    pub security: PartialSecurity,
    #[cfg(feature = "test-seed")]
    pub seed: PartialSeed,
}

#[cfg(feature = "test-seed")]
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialSeed {
    pub profile: Option<super::configuration::SeedProfile>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialAsset {
    pub upload: PartialAssetUpload,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialAssetUpload {
    pub chunk_size_bytes: Option<u64>,
    pub expiry_seconds: Option<u64>,
    pub max_file_size_bytes: Option<u64>,
    pub reap_batch_size: Option<usize>,
    pub reap_interval_seconds: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialLibrary {
    pub metadata: PartialLibraryMetadata,
    pub startup: PartialLibraryStartup,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialLibraryStartup {
    pub fail_without_media_root: Option<bool>,
    pub media_root_wait_seconds: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialLibraryMetadata {
    pub music: PartialMusicProviders,
    pub video: PartialVideoMetadata,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialMusicProviders {
    pub providers: Option<Vec<PartialMusicProvider>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialMusicProvider {
    pub index: Option<u32>,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialVideoMetadata {
    pub providers: Option<Vec<PartialVideoProvider>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialVideoProvider {
    pub api_key: Option<String>,
    pub index: Option<u32>,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialLogging {
    pub ansi: Option<bool>,
    pub level: Option<String>,
    pub max_files: Option<u32>,
    pub rotation: Option<super::configuration::Rotation>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialPersistence {
    pub sqlite3: PartialSqlite3,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialSqlite3 {
    pub max_connections: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialSecurity {
    pub jwt: PartialJwt,
    pub rate_limit: PartialRateLimit,
    pub root_admin_setup: PartialRootAdminSetup,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialRootAdminSetup {
    pub reveal: Option<bool>,
    pub ttl_seconds: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialJwt {
    pub ttl: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub(crate) struct PartialRateLimit {
    pub burst_size: Option<u32>,
    pub client_ip_header: Option<String>,
    pub period_seconds: Option<u64>,
    pub trusted_proxies: Option<String>,
}

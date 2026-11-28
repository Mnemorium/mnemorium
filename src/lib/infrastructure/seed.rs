//! Test-only seed data, compiled only with the `test-seed` feature.
//!
//! A boot applies one of the API, performance or system fixtures, named by its
//! profile; a boot that names none applies nothing. The fixtures are read from
//! the working directory, and their files and identities are grounded here
//! because SQL cannot reproduce an Argon2 hash bound to the instance pepper.

#![cfg(feature = "test-seed")]

use std::{
    fs as blocking_fs, io,
    path::{Path, PathBuf},
    time::{Duration, UNIX_EPOCH},
};

use anyhow::Context as _;
use chrono::{DateTime, Utc};
use sqlx::{SqlitePool, migrate::Migrator};
use tokio::{fs, task::spawn_blocking};
use tracing::info;

use crate::domain::model::SeedProfile;
use crate::domain::port::PasswordHasher as _;
use crate::infrastructure::outbound::argon2::Argon2PasswordHasher;

const SEED_PASSWORD: &str = "C0rrect!Horse";

const SYSTEM_SEED_PASSWORD: &str = "C0rrect!Horse";

const SEED_USERS: [SeedUser; 2] = [
    SeedUser {
        credential_id: 9001,
        email: "alice@example.com",
        role: "STANDARD",
        user_id: 9001,
        username: "alice",
    },
    SeedUser {
        credential_id: 9002,
        email: "bobby@example.com",
        role: "STANDARD",
        user_id: 9002,
        username: "bobby",
    },
];

const SYSTEM_USERS: [SeedUser; 1] = [SeedUser {
    credential_id: 10000,
    email: "coverart@example.com",
    role: "STANDARD",
    user_id: 10000,
    username: "coverart",
}];

const API_FIXTURE: &str = "test/api/seed";
const PERF_FIXTURE: &str = "test/performance/seed";
const SYSTEM_FIXTURE: &str = "test/system/seed";

const API_FILE_PREFIX: &str = "seed/";
const SYSTEM_FILE_PREFIX: &str = "system/";

const PERF_IMAGE_BYTES: u64 = 1024;
const PERF_VIDEO_BYTES: u64 = 2048;
const PERF_AUDIO_BYTES: u64 = 4096;
const PERF_STREAM_BYTES: u64 = 4_194_304;
const PERF_MODIFIED_AT_EPOCH_S: u64 = 1_577_836_800;

const PERF_BASES: [PerfBase; 4] = [
    PerfBase {
        name: "image.png",
        size_bytes: PERF_IMAGE_BYTES,
        seed: include_bytes!("../../../test/api/seed/media/cover.png"),
    },
    PerfBase {
        name: "video.mp4",
        size_bytes: PERF_VIDEO_BYTES,
        seed: include_bytes!("../../../test/api/seed/media/clip.mp4"),
    },
    PerfBase {
        name: "audio.flac",
        size_bytes: PERF_AUDIO_BYTES,
        seed: include_bytes!("../../../test/api/seed/media/track.flac"),
    },
    PerfBase {
        name: "stream.mp4",
        size_bytes: PERF_STREAM_BYTES,
        seed: include_bytes!("../../../test/api/seed/media/audiovisual.mp4"),
    },
];

struct PerfBase {
    name: &'static str,
    seed: &'static [u8],
    size_bytes: u64,
}

struct SeedUser {
    credential_id: i64,
    email: &'static str,
    role: &'static str,
    user_id: i64,
    username: &'static str,
}

pub(crate) async fn apply(
    pool: &SqlitePool,
    pepper: &str,
    library_root: &Path,
    profile: Option<SeedProfile>,
) -> anyhow::Result<()> {
    let Some(selected) = profile else {
        return Ok(());
    };

    fs::create_dir_all(library_root).await?;

    match selected {
        SeedProfile::Api => seed_api(pool, pepper, library_root).await?,
        SeedProfile::Perf => {
            seed_api(pool, pepper, library_root).await?;
            seed_perf(pool, library_root).await?;
        }
        SeedProfile::System => seed_system(pool, pepper, library_root).await?,
    }

    place_seeded_assets(pool).await?;

    info!(profile = ?selected, "test seed data applied");
    Ok(())
}

async fn place_seeded_assets(pool: &SqlitePool) -> anyhow::Result<()> {
    sqlx::query(
        "UPDATE resource
         SET
             auth_parent_id = (
                 SELECT parent.resource_id
                 FROM gallery_item
                 INNER JOIN resource AS parent
                     ON
                         parent.kind = 'GALLERY_ITEM'
                         AND parent.entity_id = gallery_item.gallery_item_id
                 WHERE gallery_item.image_id = resource.entity_id
             ),
             owner_id = (
                 SELECT gallery.user_id
                 FROM gallery_item
                 INNER JOIN gallery
                     ON gallery.gallery_id = gallery_item.gallery_id
                 WHERE gallery_item.image_id = resource.entity_id
             )
         WHERE
             kind = 'IMAGE'
             AND auth_parent_id IS NULL
             AND EXISTS (
                 SELECT 1 FROM gallery_item
                 WHERE gallery_item.image_id = resource.entity_id
             )",
    )
    .execute(pool)
    .await?;
    sqlx::query(
        "UPDATE resource
         SET
             auth_parent_id = (
                 SELECT parent.resource_id
                 FROM gallery_item
                 INNER JOIN resource AS parent
                     ON
                         parent.kind = 'GALLERY_ITEM'
                         AND parent.entity_id = gallery_item.gallery_item_id
                 WHERE gallery_item.video_id = resource.entity_id
             ),
             owner_id = (
                 SELECT gallery.user_id
                 FROM gallery_item
                 INNER JOIN gallery
                     ON gallery.gallery_id = gallery_item.gallery_id
                 WHERE gallery_item.video_id = resource.entity_id
             )
         WHERE
             kind = 'VIDEO'
             AND auth_parent_id IS NULL
             AND EXISTS (
                 SELECT 1 FROM gallery_item
                 WHERE gallery_item.video_id = resource.entity_id
             )",
    )
    .execute(pool)
    .await?;
    sqlx::query(
        "UPDATE resource
         SET
             auth_parent_id = (
                 SELECT parent.resource_id
                 FROM music_playlist
                 INNER JOIN resource AS parent
                     ON
                         parent.kind = 'MUSIC_PLAYLIST'
                         AND parent.entity_id = music_playlist.music_playlist_id
                 WHERE music_playlist.cover_image_id = resource.entity_id
             ),
             owner_id = (
                 SELECT music_playlist.user_id
                 FROM music_playlist
                 WHERE music_playlist.cover_image_id = resource.entity_id
             )
         WHERE
             kind = 'IMAGE'
             AND auth_parent_id IS NULL
             AND EXISTS (
                 SELECT 1 FROM music_playlist
                 WHERE music_playlist.cover_image_id = resource.entity_id
             )",
    )
    .execute(pool)
    .await?;
    sqlx::query(
        "UPDATE resource
         SET
             auth_parent_id = COALESCE(
                 (
                     SELECT parent.resource_id
                     FROM movie
                     INNER JOIN resource AS parent
                         ON
                             parent.kind = 'MOVIE'
                             AND parent.entity_id = movie.movie_id
                     WHERE movie.cover_image_id = resource.entity_id
                 ),
                 (
                     SELECT parent.resource_id
                     FROM series
                     INNER JOIN resource AS parent
                         ON
                             parent.kind = 'SERIES'
                             AND parent.entity_id = series.series_id
                     WHERE series.cover_image_id = resource.entity_id
                 ),
                 (
                     SELECT parent.resource_id
                     FROM season
                     INNER JOIN resource AS parent
                         ON
                             parent.kind = 'SEASON'
                             AND parent.entity_id = season.season_id
                     WHERE season.cover_image_id = resource.entity_id
                 ),
                 (
                     SELECT parent.resource_id
                     FROM music_album
                     INNER JOIN resource AS parent
                         ON
                             parent.kind = 'MUSIC_ALBUM'
                             AND parent.entity_id = music_album.music_album_id
                     WHERE music_album.cover_image_id = resource.entity_id
                 ),
                 (
                     SELECT parent.resource_id
                     FROM music_group
                     INNER JOIN resource AS parent
                         ON
                             parent.kind = 'MUSIC_GROUP'
                             AND parent.entity_id = music_group.music_group_id
                     WHERE music_group.cover_image_id = resource.entity_id
                 )
             ),
             owner_id = (SELECT user_id FROM user WHERE user_id = 0)
         WHERE
             kind = 'IMAGE'
             AND auth_parent_id IS NULL
             AND (
                 EXISTS (
                     SELECT 1 FROM movie
                     WHERE movie.cover_image_id = resource.entity_id
                 )
                 OR EXISTS (
                     SELECT 1 FROM series
                     WHERE series.cover_image_id = resource.entity_id
                 )
                 OR EXISTS (
                     SELECT 1 FROM season
                     WHERE season.cover_image_id = resource.entity_id
                 )
                 OR EXISTS (
                     SELECT 1 FROM music_album
                     WHERE music_album.cover_image_id = resource.entity_id
                 )
                 OR EXISTS (
                     SELECT 1 FROM music_group
                     WHERE music_group.cover_image_id = resource.entity_id
                 )
             )",
    )
    .execute(pool)
    .await?;
    sqlx::query(
        "UPDATE resource
         SET
             auth_parent_id = COALESCE(
                 (
                     SELECT parent.resource_id
                     FROM movie
                     INNER JOIN resource AS parent
                         ON
                             parent.kind = 'MOVIE'
                             AND parent.entity_id = movie.movie_id
                     WHERE movie.video_id = resource.entity_id
                 ),
                 (
                     SELECT parent.resource_id
                     FROM episode
                     INNER JOIN resource AS parent
                         ON
                             parent.kind = 'EPISODE'
                             AND parent.entity_id = episode.episode_id
                     WHERE episode.video_id = resource.entity_id
                 )
             ),
             owner_id = (SELECT user_id FROM user WHERE user_id = 0)
         WHERE
             kind = 'VIDEO'
             AND auth_parent_id IS NULL
             AND (
                 EXISTS (
                     SELECT 1 FROM movie
                     WHERE movie.video_id = resource.entity_id
                 )
                 OR EXISTS (
                     SELECT 1 FROM episode
                     WHERE episode.video_id = resource.entity_id
                 )
             )",
    )
    .execute(pool)
    .await?;
    sqlx::query(
        "UPDATE resource
         SET
             auth_parent_id = (
                 SELECT parent.resource_id
                 FROM music_recording
                 INNER JOIN resource AS parent
                     ON
                         parent.kind = 'MUSIC_RECORDING'
                         AND parent.entity_id = music_recording.music_recording_id
                 WHERE music_recording.audio_id = resource.entity_id
             ),
             owner_id = (SELECT user_id FROM user WHERE user_id = 0)
         WHERE
             kind = 'AUDIO'
             AND auth_parent_id IS NULL
             AND EXISTS (
                 SELECT 1 FROM music_recording
                 WHERE music_recording.audio_id = resource.entity_id
             )",
    )
    .execute(pool)
    .await?;
    sqlx::query(
        "UPDATE resource
         SET
             auth_parent_id = (
                 SELECT typed.resource_id
                 FROM resource AS typed
                 WHERE
                     typed.kind = 'IMAGE'
                     AND EXISTS (
                         SELECT 1 FROM image
                         WHERE
                             image.image_id = typed.entity_id
                             AND image.file_id = resource.entity_id
                     )
                 UNION ALL
                 SELECT typed.resource_id
                 FROM resource AS typed
                 WHERE
                     typed.kind = 'VIDEO'
                     AND EXISTS (
                         SELECT 1 FROM video
                         WHERE
                             video.video_id = typed.entity_id
                             AND video.file_id = resource.entity_id
                     )
                 UNION ALL
                 SELECT typed.resource_id
                 FROM resource AS typed
                 WHERE
                     typed.kind = 'AUDIO'
                     AND EXISTS (
                         SELECT 1 FROM audio
                         WHERE
                             audio.audio_id = typed.entity_id
                             AND audio.file_id = resource.entity_id
                     )
                 LIMIT 1
             ),
             owner_id = (
                 SELECT typed.owner_id
                 FROM resource AS typed
                 WHERE
                     typed.kind = 'IMAGE'
                     AND EXISTS (
                         SELECT 1 FROM image
                         WHERE
                             image.image_id = typed.entity_id
                             AND image.file_id = resource.entity_id
                     )
                 UNION ALL
                 SELECT typed.owner_id
                 FROM resource AS typed
                 WHERE
                     typed.kind = 'VIDEO'
                     AND EXISTS (
                         SELECT 1 FROM video
                         WHERE
                             video.video_id = typed.entity_id
                             AND video.file_id = resource.entity_id
                     )
                 UNION ALL
                 SELECT typed.owner_id
                 FROM resource AS typed
                 WHERE
                     typed.kind = 'AUDIO'
                     AND EXISTS (
                         SELECT 1 FROM audio
                         WHERE
                             audio.audio_id = typed.entity_id
                             AND audio.file_id = resource.entity_id
                     )
                 LIMIT 1
             )
         WHERE kind = 'FILE' AND auth_parent_id IS NULL",
    )
    .execute(pool)
    .await?;
    Ok(())
}

async fn seed_api(pool: &SqlitePool, pepper: &str, library_root: &Path) -> anyhow::Result<()> {
    let accounts = seed_identities(pool, pepper, &SEED_USERS, SEED_PASSWORD).await?;
    apply_fixture(pool, API_FIXTURE, "_sqlx_seeds_api").await?;
    ground_files(pool, API_FIXTURE, library_root, API_FILE_PREFIX).await?;

    if accounts > 0 {
        show_demo_accounts();
    }
    Ok(())
}

async fn seed_perf(pool: &SqlitePool, library_root: &Path) -> anyhow::Result<()> {
    // important: The hardlink bases are written before the migrator so a row can only be
    // created once its bytes are available. Grounding the visible links waits
    // for the migrator: the rows are what name them.
    prepare_perf_bases(library_root).await?;

    apply_fixture(pool, PERF_FIXTURE, "_sqlx_seeds_perf").await?;

    // important: A row without its file is deleted by the startup scan, and a file without
    // its row is registered and probed. Both are paid for on every `test-seed`
    // boot, so the seed leaves neither state behind.
    seed_perf_links(pool, library_root).await?;
    Ok(())
}

async fn seed_system(pool: &SqlitePool, pepper: &str, library_root: &Path) -> anyhow::Result<()> {
    let accounts = seed_identities(pool, pepper, &SYSTEM_USERS, SYSTEM_SEED_PASSWORD).await?;
    apply_fixture(pool, SYSTEM_FIXTURE, "_sqlx_seeds_system").await?;
    ground_files(pool, SYSTEM_FIXTURE, library_root, SYSTEM_FILE_PREFIX).await?;

    if accounts > 0 {
        show_system_account();
    }
    Ok(())
}

async fn apply_fixture(
    pool: &SqlitePool,
    fixture: &str,
    table_name: &'static str,
) -> anyhow::Result<()> {
    let directory = Path::new(fixture).join("sql");
    let mut migrator = Migrator::new(directory.as_path()).await.with_context(|| {
        format!(
            "the seed fixture {} is absent; mount or link the fixture tree beside the working directory",
            directory.display()
        )
    })?;
    migrator.dangerous_set_table_name(table_name);
    migrator.run(pool).await?;
    Ok(())
}

async fn seed_identities(
    pool: &SqlitePool,
    pepper: &str,
    users: &[SeedUser],
    password: &str,
) -> anyhow::Result<u64> {
    let hasher = Argon2PasswordHasher::new(pepper.as_bytes().to_vec());
    let mut created = 0u64;

    for account in users {
        let password_hash = hasher.hash_password(password).await?;
        sqlx::query(
            "INSERT INTO credential (credential_id, password_hash)
             VALUES (?1, ?2)
             ON CONFLICT DO NOTHING",
        )
        .bind(account.credential_id)
        .bind(&password_hash)
        .execute(pool)
        .await?;

        let inserted = sqlx::query(
            "INSERT INTO user (user_id, role, username, email, credential_id)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT DO NOTHING",
        )
        .bind(account.user_id)
        .bind(account.role)
        .bind(account.username)
        .bind(account.email)
        .bind(account.credential_id)
        .execute(pool)
        .await?
        .rows_affected();

        created = created.saturating_add(inserted);

        // important: Every account is a resource under the instance root, and the Admin
        // role grant gives the seeded Admin owner-level reach over it
        // (`REQ-USER-021`, `REQ-AUTHORIZATION-035`).
        sqlx::query(
            "INSERT INTO resource (kind, entity_id, owner_id, auth_parent_id, visibility)
             VALUES ('USER', ?1, NULL, 1, 'PRIVATE')
             ON CONFLICT DO NOTHING",
        )
        .bind(account.user_id)
        .execute(pool)
        .await?;
        sqlx::query(
            "INSERT INTO grant (
                 principal_kind, principal_id, principal_role, resource_id,
                 role, child_kind, effect
             )
             SELECT 'ROLE', NULL, 'ADMIN', resource_id, 'OWNER', 'ALL', 'ALLOW'
             FROM resource WHERE kind = 'USER' AND entity_id = ?1
             ON CONFLICT DO NOTHING",
        )
        .bind(account.user_id)
        .execute(pool)
        .await?;
    }

    Ok(created)
}

async fn ground_files(
    pool: &SqlitePool,
    fixture: &str,
    library_root: &Path,
    prefix: &str,
) -> anyhow::Result<()> {
    let pattern = format!("{prefix}%");
    let rows: Vec<(i64, String, i64, chrono::NaiveDateTime)> = sqlx::query_as(
        "SELECT file_id, path, size_bytes, modified_at FROM file
         WHERE path LIKE ?1
         ORDER BY file_id",
    )
    .bind(&pattern)
    .fetch_all(pool)
    .await?;

    let media = Path::new(fixture).join("media");

    for (file_id, path, recorded_size, recorded_at) in rows {
        let absolute = library_root.join(&path);

        if !absolute.exists() {
            let name = Path::new(&path)
                .file_name()
                .with_context(|| format!("the seeded file {path} names no file to copy"))?;
            let source = media.join(name);
            if let Some(directory) = absolute.parent() {
                fs::create_dir_all(directory).await?;
            }
            fs::copy(&source, &absolute).await.with_context(|| {
                format!(
                    "the seed fixture file {} is absent; mount or link the fixture tree beside the working directory",
                    source.display()
                )
            })?;
        }

        let metadata = fs::metadata(&absolute)
            .await
            .with_context(|| format!("the seeded file {path} is absent from the library root"))?;
        let size_bytes = i64::try_from(metadata.len())?;
        let modified_at = DateTime::<Utc>::from(metadata.modified()?).naive_utc();
        if recorded_size == size_bytes && recorded_at == modified_at {
            continue;
        }

        sqlx::query("UPDATE file SET size_bytes = ?1, modified_at = ?2 WHERE file_id = ?3")
            .bind(size_bytes)
            .bind(modified_at)
            .bind(file_id)
            .execute(pool)
            .await?;
    }

    Ok(())
}

async fn prepare_perf_bases(library_root: &Path) -> anyhow::Result<()> {
    let directory: PathBuf = library_root.join("perf/.base");
    fs::create_dir_all(&directory).await?;
    let modified = UNIX_EPOCH
        .checked_add(Duration::from_secs(PERF_MODIFIED_AT_EPOCH_S))
        .context("the perf base instant is representable")?;

    for base in &PERF_BASES {
        let path = directory.join(base.name);
        let length = usize::try_from(base.size_bytes)?;
        let needs_write =
            blocking_fs::metadata(&path).map_or(true, |metadata| metadata.len() != base.size_bytes);
        if needs_write {
            let mut bytes = Vec::with_capacity(length);
            while bytes.len() < length {
                let remaining = length.saturating_sub(bytes.len());
                let take = remaining.min(base.seed.len());
                let piece = base
                    .seed
                    .get(..take)
                    .context("the base seed slice is in range")?;
                bytes.extend_from_slice(piece);
            }
            fs::write(&path, &bytes).await?;
        }

        let stamped = path.clone();
        spawn_blocking(move || -> io::Result<()> {
            let file = blocking_fs::File::options().write(true).open(&stamped)?;
            file.set_times(blocking_fs::FileTimes::new().set_modified(modified))
        })
        .await
        .map_err(|error| anyhow::anyhow!("the base stamp task failed: {error}"))??;
    }

    Ok(())
}

async fn seed_perf_links(pool: &SqlitePool, library_root: &Path) -> anyhow::Result<()> {
    let rows: Vec<(String, String, i64)> =
        sqlx::query_as("SELECT path, mime_type_id, size_bytes FROM file WHERE path LIKE 'perf/%'")
            .fetch_all(pool)
            .await?;
    if rows.is_empty() {
        return Ok(());
    }

    let root = library_root.to_path_buf();
    let modified = UNIX_EPOCH
        .checked_add(Duration::from_secs(PERF_MODIFIED_AT_EPOCH_S))
        .context("the perf base instant is representable")?;
    spawn_blocking(move || -> anyhow::Result<()> {
        let base_directory = root.join("perf/.base");
        for row in &rows {
            let relative = &row.0;
            let expected = u64::try_from(row.2)?;
            let base = match (row.1.as_str(), expected) {
                ("image/png", _) => "image.png",
                ("audio/flac", _) => "audio.flac",
                ("video/mp4", PERF_STREAM_BYTES) => "stream.mp4",
                ("video/mp4", _) => "video.mp4",
                _ => continue,
            };
            let link = root.join(relative);
            let matches = blocking_fs::metadata(&link).is_ok_and(|metadata| {
                metadata.len() == expected
                    && metadata.modified().is_ok_and(|instant| instant == modified)
            });
            if matches {
                continue;
            }
            if let Some(parent) = link.parent() {
                blocking_fs::create_dir_all(parent)?;
            }
            match blocking_fs::remove_file(&link) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
            blocking_fs::hard_link(base_directory.join(base), &link)?;
            let grounded = blocking_fs::metadata(&link).is_ok_and(|metadata| {
                metadata.len() == expected
                    && metadata.modified().is_ok_and(|instant| instant == modified)
            });
            if !grounded {
                anyhow::bail!(
                    "the seeded file {} does not match its base after a hardlink",
                    link.display()
                );
            }
        }
        Ok(())
    })
    .await
    .map_err(|error| anyhow::anyhow!("the perf link task failed: {error}"))??;

    Ok(())
}

#[expect(
    clippy::print_stdout,
    reason = "the seeded password is fixed test data, not an operational secret, and the operator needs it to sign in"
)]
fn show_demo_accounts() {
    println!(
        "Test seed applied; the demo accounts alice and bobby share the password '{SEED_PASSWORD}'"
    );
}

#[expect(
    clippy::print_stdout,
    reason = "the seeded password is fixed test data, not an operational secret, and the operator needs it to sign in"
)]
fn show_system_account() {
    println!(
        "Test seed applied; the demo account coverart uses the password '{SYSTEM_SEED_PASSWORD}'"
    );
}

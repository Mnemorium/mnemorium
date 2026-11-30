//! The SQLite `MusicAlbum` repository adapter.

use std::collections::HashMap;

use sqlx::{QueryBuilder, Sqlite, Transaction};

use crate::domain::NumericID;
use crate::domain::model::{
    MediumIndex, MusicAlbum, MusicMedium, MusicRecording, ProductionType, TrackIndex,
};
use crate::domain::port::{
    MusicAlbumFilter, MusicAlbumRepository, MusicRecordingFilter, RepositoryError,
};

use super::error_mapping::stored_data_invalid;
use super::model::{MusicAlbumRow, MusicAlbumSummaryRow, MusicMediumTrackCountRow};

use super::query_filter::push_filter;

pub(crate) struct SqlxMusicAlbumRepository<'transaction> {
    transaction: &'transaction mut Transaction<'static, Sqlite>,
}

impl<'transaction> SqlxMusicAlbumRepository<'transaction> {
    #[must_use]
    pub(crate) fn new(transaction: &'transaction mut Transaction<'static, Sqlite>) -> Self {
        Self { transaction }
    }
}

type HydratedMedium = (NumericID, MediumIndex, Vec<MusicRecording>);

impl SqlxMusicAlbumRepository<'_> {
    async fn album_medium(
        &mut self,
        album_id: NumericID,
        medium_index: u8,
    ) -> Result<Option<MusicMedium>, RepositoryError> {
        let album = self
            .search(&MusicAlbumFilter {
                id: Some(album_id),
                ..MusicAlbumFilter::default()
            })
            .await?
            .into_iter()
            .next();
        Ok(album.and_then(|found| {
            found
                .mediums()
                .iter()
                .find(|medium| medium.index().index() == medium_index)
                .cloned()
        }))
    }

    async fn replace_genres(
        &mut self,
        album_id: NumericID,
        genre_ids: &[String],
    ) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM music_album_genre WHERE music_album_id = ?")
            .bind(album_id)
            .execute(&mut **self.transaction)
            .await?;
        for genre_id in genre_ids {
            let stored_genre = genre_id.to_ascii_uppercase();
            sqlx::query("INSERT OR IGNORE INTO genre (genre_id) VALUES (?)")
                .bind(&stored_genre)
                .execute(&mut **self.transaction)
                .await?;
            sqlx::query("INSERT INTO music_album_genre (music_album_id, genre_id) VALUES (?1, ?2)")
                .bind(album_id)
                .bind(&stored_genre)
                .execute(&mut **self.transaction)
                .await?;
        }
        Ok(())
    }

    async fn upsert_medium(
        &mut self,
        album_id: NumericID,
        medium: MediumIndex,
    ) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO music_medium (music_album_id, type, medium_index)
             VALUES (?1, ?2, ?3)
             ON CONFLICT (music_album_id, medium_index) DO UPDATE SET
                type = excluded.type",
        )
        .bind(album_id)
        .bind(medium.as_wire())
        .bind(i64::from(medium.index()))
        .execute(&mut **self.transaction)
        .await?;
        Ok(())
    }
}

impl MusicAlbumRepository for SqlxMusicAlbumRepository<'_> {
    async fn count_tracks_by_album(
        &mut self,
        album_ids: &[NumericID],
    ) -> Result<Vec<(NumericID, MediumIndex, u64)>, RepositoryError> {
        if album_ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut builder = QueryBuilder::<Sqlite>::new(
            "SELECT music_medium.music_album_id,
                    music_medium.medium_index,
                    music_medium.type AS medium_type,
                    COUNT(music_track.music_track_id) AS tracks
             FROM music_medium
             LEFT JOIN music_track
                 ON music_track.music_medium_id = music_medium.music_medium_id
             WHERE music_medium.music_album_id IN (",
        );
        let mut separated = builder.separated(", ");
        for album_id in album_ids {
            separated.push_bind(album_id);
        }
        separated.push_unseparated(
            ") GROUP BY music_medium.music_medium_id
               ORDER BY music_medium.music_album_id, music_medium.medium_index",
        );
        let rows = builder
            .build_query_as::<MusicMediumTrackCountRow>()
            .fetch_all(&mut **self.transaction)
            .await?;
        rows.iter()
            .map(|row| {
                let index = u8::try_from(row.medium_index)
                    .map_err(|_| stored_data_invalid("medium_index_out_of_range"))?;
                let medium_index = MediumIndex::from_wire(&row.medium_type, index)
                    .ok_or_else(|| stored_data_invalid("unknown_medium_type"))?;
                Ok((row.music_album_id, medium_index, row.tracks))
            })
            .collect()
    }

    async fn create(&mut self, album: MusicAlbum) -> Result<MusicAlbum, RepositoryError> {
        let album_id = sqlx::query_scalar::<_, NumericID>(
            "INSERT INTO music_album (
                name, release_date, production_type, cover_image_id, music_group_id
             )
             VALUES (?1, ?2, ?3, ?4, ?5)
             RETURNING music_album_id",
        )
        .bind(album.name())
        .bind(album.release_date())
        .bind(album.production_type().map(ProductionType::as_wire))
        .bind(album.cover_image_id())
        .bind(album.music_group_id())
        .fetch_one(&mut **self.transaction)
        .await?;

        self.replace_genres(album_id, album.genre_ids()).await?;

        self.search(&MusicAlbumFilter {
            id: Some(album_id),
            ..MusicAlbumFilter::default()
        })
        .await?
        .into_iter()
        .next()
        .ok_or(RepositoryError::OperationFailed)
    }
    async fn delete_recording(
        &mut self,
        filter: &MusicRecordingFilter,
    ) -> Result<bool, RepositoryError> {
        let mut builder = QueryBuilder::<Sqlite>::new("DELETE FROM music_recording");
        let mut first = true;

        if let Some(audio_id) = filter.audio_id {
            push_filter(&mut first, &mut builder, "audio_id = ", audio_id);
        }
        if let Some(isrc_code) = filter.isrc_code.as_deref() {
            push_filter(&mut first, &mut builder, "isrc_code = ", isrc_code);
        }
        if let Some(name) = filter.name.as_deref() {
            push_filter(&mut first, &mut builder, "name = ", name);
        }

        let result = builder.build().execute(&mut **self.transaction).await?;
        Ok(result.rows_affected() > 0)
    }

    async fn medium_id(
        &mut self,
        album_id: NumericID,
        medium_index: u8,
    ) -> Result<Option<NumericID>, RepositoryError> {
        let found = sqlx::query_scalar::<_, NumericID>(
            "SELECT music_medium_id
             FROM music_medium
             WHERE music_album_id = ?1 AND medium_index = ?2",
        )
        .bind(album_id)
        .bind(i64::from(medium_index))
        .fetch_optional(&mut **self.transaction)
        .await?;
        Ok(found)
    }

    async fn save(&mut self, album: MusicAlbum) -> Result<MusicAlbum, RepositoryError> {
        sqlx::query(
            "INSERT INTO music_album (
                music_album_id, name, release_date, production_type,
                cover_image_id, music_group_id
             )
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (music_album_id) DO UPDATE SET
                name = excluded.name,
                release_date = excluded.release_date,
                production_type = excluded.production_type,
                cover_image_id = excluded.cover_image_id,
                music_group_id = excluded.music_group_id",
        )
        .bind(album.id())
        .bind(album.name())
        .bind(album.release_date())
        .bind(album.production_type().map(ProductionType::as_wire))
        .bind(album.cover_image_id())
        .bind(album.music_group_id())
        .execute(&mut **self.transaction)
        .await?;

        self.replace_genres(album.id(), album.genre_ids()).await?;

        sqlx::query("DELETE FROM music_medium WHERE music_album_id = ?")
            .bind(album.id())
            .execute(&mut **self.transaction)
            .await?;

        for medium in album.mediums() {
            self.upsert_medium(album.id(), medium.index()).await?;
            let medium_id = sqlx::query_scalar::<_, NumericID>(
                "SELECT music_medium_id
                 FROM music_medium
                 WHERE music_album_id = ?1 AND medium_index = ?2",
            )
            .bind(album.id())
            .bind(i64::from(medium.index().index()))
            .fetch_one(&mut **self.transaction)
            .await?;

            for recording in medium.tracks() {
                let track_index = recording
                    .index()
                    .medium_index()
                    .ok_or_else(|| stored_data_invalid("missing_medium_index"))?;
                sqlx::query(
                    "UPDATE music_recording
                     SET name = ?1, isrc_code = ?2
                     WHERE music_recording_id = ?3",
                )
                .bind(recording.name())
                .bind(recording.isrc_code())
                .bind(recording.id())
                .execute(&mut **self.transaction)
                .await?;
                sqlx::query(
                    "INSERT INTO music_track (track_index, music_medium_id, music_recording_id)
                     VALUES (?1, ?2, ?3)",
                )
                .bind(i64::from(track_index))
                .bind(medium_id)
                .bind(recording.id())
                .execute(&mut **self.transaction)
                .await?;
            }
        }

        self.search(&MusicAlbumFilter {
            id: Some(album.id()),
            ..MusicAlbumFilter::default()
        })
        .await?
        .into_iter()
        .next()
        .ok_or(RepositoryError::OperationFailed)
    }

    async fn save_medium(
        &mut self,
        album_id: NumericID,
        medium: MusicMedium,
    ) -> Result<Option<MusicMedium>, RepositoryError> {
        let album_exists =
            sqlx::query_scalar::<_, i64>("SELECT 1 FROM music_album WHERE music_album_id = ?")
                .bind(album_id)
                .fetch_optional(&mut **self.transaction)
                .await?
                .is_some();
        if !album_exists {
            return Ok(None);
        }

        self.upsert_medium(album_id, medium.index()).await?;
        let medium_id = sqlx::query_scalar::<_, NumericID>(
            "SELECT music_medium_id
             FROM music_medium
             WHERE music_album_id = ?1 AND medium_index = ?2",
        )
        .bind(album_id)
        .bind(i64::from(medium.index().index()))
        .fetch_one(&mut **self.transaction)
        .await?;

        if !medium.tracks().is_empty() {
            let mut delete = QueryBuilder::<Sqlite>::new(
                "DELETE FROM music_track
                 WHERE music_medium_id IS NOT NULL AND music_recording_id IN (",
            );
            let mut separated = delete.separated(", ");
            for recording in medium.tracks() {
                separated.push_bind(recording.id());
            }
            separated.push_unseparated(")");
            delete.build().execute(&mut **self.transaction).await?;
        }

        for recording in medium.tracks() {
            let track_index = recording
                .index()
                .medium_index()
                .ok_or_else(|| stored_data_invalid("missing_medium_index"))?;
            sqlx::query(
                "INSERT INTO music_track (track_index, music_medium_id, music_recording_id)
                 VALUES (?1, ?2, ?3)",
            )
            .bind(i64::from(track_index))
            .bind(medium_id)
            .bind(recording.id())
            .execute(&mut **self.transaction)
            .await?;
        }

        self.album_medium(album_id, medium.index().index()).await
    }

    async fn save_recording(
        &mut self,
        recording: MusicRecording,
    ) -> Result<Option<MusicRecording>, RepositoryError> {
        let result = sqlx::query(
            "UPDATE music_recording
             SET name = ?1, isrc_code = ?2
             WHERE music_recording_id = ?3",
        )
        .bind(recording.name())
        .bind(recording.isrc_code())
        .bind(recording.id())
        .execute(&mut **self.transaction)
        .await?;
        if result.rows_affected() == 0 {
            return Ok(None);
        }
        Ok(Some(recording))
    }

    async fn search(
        &mut self,
        filter: &MusicAlbumFilter,
    ) -> Result<Vec<MusicAlbum>, RepositoryError> {
        let mut builder = QueryBuilder::<Sqlite>::new(
            "SELECT
                music_album.music_album_id,
                music_album.name,
                music_album.release_date,
                music_album.production_type,
                music_album.cover_image_id,
                music_album.music_group_id,
                COALESCE((
                    SELECT GROUP_CONCAT(genre_id, ',')
                    FROM (
                        SELECT genre_id
                        FROM music_album_genre
                        WHERE music_album_genre.music_album_id = music_album.music_album_id
                        ORDER BY genre_id
                    )
                ), '') AS genres,
                music_medium.music_medium_id,
                music_medium.medium_index,
                music_medium.type AS medium_type,
                music_recording.music_recording_id,
                music_recording.name AS recording_name,
                music_recording.isrc_code,
                music_recording.audio_id,
                file.file_id,
                music_track.track_index
            FROM music_album
            LEFT JOIN music_medium
                ON music_medium.music_album_id = music_album.music_album_id
            LEFT JOIN music_track
                ON music_track.music_medium_id = music_medium.music_medium_id
            LEFT JOIN music_recording
                ON music_recording.music_recording_id = music_track.music_recording_id
            LEFT JOIN audio ON audio.audio_id = music_recording.audio_id
            LEFT JOIN file ON file.file_id = audio.file_id",
        );
        let mut first = true;

        if let Some(id) = filter.id {
            push_filter(
                &mut first,
                &mut builder,
                "music_album.music_album_id = ",
                id,
            );
        }
        if let Some(music_group_id) = filter.music_group_id {
            push_filter(
                &mut first,
                &mut builder,
                "music_album.music_group_id = ",
                music_group_id,
            );
        }
        if let Some(name) = filter.name.as_deref() {
            push_filter(&mut first, &mut builder, "music_album.name = ", name);
        }
        if let Some(audio_id) = filter.audio_id {
            push_filter(
                &mut first,
                &mut builder,
                "music_recording.audio_id = ",
                audio_id,
            );
        }

        // important: The album, its mediums and their recording occurrences make one
        // aggregate read, so the order fixes both the medium collection order and
        // each medium's play order. A stable album identifier also makes the
        // caller's offset/limit pagination deterministic (`ListAlbums` pages in
        // memory).
        builder.push(
            " ORDER BY music_album.music_album_id, music_medium.medium_index, music_track.track_index",
        );

        let rows = builder
            .build_query_as::<MusicAlbumRow>()
            .fetch_all(&mut **self.transaction)
            .await?;

        // important: The rows repeat an album once per track and arrive ordered by album,
        // then medium index, then track index, so one pass groups them without
        // re-sorting. The medium surrogate identifier keys the group; the domain
        // identity is the validated `MediumIndex`.
        let mut mediums: HashMap<NumericID, Vec<HydratedMedium>> = HashMap::new();
        let mut album_ids: Vec<NumericID> = Vec::new();

        for row in &rows {
            if album_ids.last() != Some(&row.music_album_id) {
                album_ids.push(row.music_album_id);
            }
            let Some(medium_id) = row.music_medium_id else {
                continue;
            };
            let medium_index_raw = row
                .medium_index
                .ok_or_else(|| stored_data_invalid("missing_medium_index"))?;
            let medium_index = u8::try_from(medium_index_raw)
                .map_err(|_| stored_data_invalid("medium_index_out_of_range"))?;
            let medium_type = row
                .medium_type
                .clone()
                .ok_or_else(|| stored_data_invalid("missing_medium_type"))?;
            let medium_identity = MediumIndex::from_wire(&medium_type, medium_index)
                .ok_or_else(|| stored_data_invalid("unknown_medium_type"))?;
            let album_mediums = mediums.entry(row.music_album_id).or_default();
            if album_mediums.last().map(|medium| medium.0) != Some(medium_id) {
                album_mediums.push((medium_id, medium_identity, Vec::new()));
            }
            let Some(recording_id) = row.music_recording_id else {
                continue;
            };
            let track_index_raw = row
                .track_index
                .ok_or_else(|| stored_data_invalid("missing_track_index"))?;
            let track_index = u8::try_from(track_index_raw)
                .map_err(|_| stored_data_invalid("track_index_out_of_range"))?;
            let recording = MusicRecording::try_new(
                recording_id,
                row.recording_name.clone(),
                row.isrc_code.clone(),
                row.audio_id
                    .ok_or_else(|| stored_data_invalid("missing_audio_id"))?,
                row.file_id
                    .ok_or_else(|| stored_data_invalid("missing_file_id"))?,
                None,
                TrackIndex::MediumIndex(track_index),
            )
            .map_err(|_| stored_data_invalid("invalid_recording"))?;
            if let Some(medium) = mediums
                .get_mut(&row.music_album_id)
                .and_then(|hydrated| hydrated.last_mut())
            {
                medium.2.push(recording);
            }
        }

        let mut albums = Vec::with_capacity(album_ids.len());
        for album_id in album_ids {
            let row = rows
                .iter()
                .find(|row| row.music_album_id == album_id)
                .ok_or_else(|| stored_data_invalid("missing_album_row"))?;
            let album_mediums = mediums
                .remove(&album_id)
                .unwrap_or_default()
                .into_iter()
                .map(|(_, index, tracks)| MusicMedium::new(index, tracks))
                .collect();
            albums.push(
                MusicAlbum::try_new(
                    album_id,
                    row.name.clone(),
                    row.release_date,
                    row.production_type
                        .as_deref()
                        .and_then(ProductionType::from_wire),
                    row.genres
                        .split(',')
                        .filter(|genre| !genre.is_empty())
                        .map(str::to_owned)
                        .collect(),
                    row.music_group_id,
                    None,
                    row.cover_image_id,
                    album_mediums,
                )
                .map_err(|_| stored_data_invalid("invalid_album"))?,
            );
        }
        Ok(albums)
    }

    async fn search_recordings(
        &mut self,
        filter: &MusicRecordingFilter,
    ) -> Result<Vec<MusicRecording>, RepositoryError> {
        let mut builder = QueryBuilder::<Sqlite>::new(
            "SELECT
                music_recording.music_recording_id,
                music_recording.name,
                music_recording.isrc_code,
                music_recording.audio_id,
                file.file_id,
                music_track.track_index
            FROM music_recording
            INNER JOIN audio ON audio.audio_id = music_recording.audio_id
            INNER JOIN file ON file.file_id = audio.file_id
            LEFT JOIN music_track
                ON music_track.music_recording_id = music_recording.music_recording_id
                AND music_track.music_medium_id IS NOT NULL",
        );
        let mut first = true;

        if let Some(audio_id) = filter.audio_id {
            push_filter(
                &mut first,
                &mut builder,
                "music_recording.audio_id = ",
                audio_id,
            );
        }
        if let Some(id) = filter.id {
            push_filter(
                &mut first,
                &mut builder,
                "music_recording.music_recording_id = ",
                id,
            );
        }
        if let Some(isrc_code) = filter.isrc_code.as_deref() {
            push_filter(
                &mut first,
                &mut builder,
                "music_recording.isrc_code = ",
                isrc_code,
            );
        }
        if let Some(name) = filter.name.as_deref() {
            push_filter(&mut first, &mut builder, "music_recording.name = ", name);
        }
        builder.push(" ORDER BY music_recording.music_recording_id");

        let rows = builder
            .build_query_as::<RecordingSearchRow>()
            .fetch_all(&mut **self.transaction)
            .await?;

        rows.into_iter()
            .map(|row| {
                let index = match row.track_index {
                    Some(raw) => TrackIndex::MediumIndex(
                        u8::try_from(raw)
                            .map_err(|_| stored_data_invalid("track_index_out_of_range"))?,
                    ),
                    None => TrackIndex::Unplaced,
                };
                MusicRecording::try_new(
                    row.music_recording_id,
                    row.name,
                    row.isrc_code,
                    row.audio_id,
                    row.file_id,
                    None,
                    index,
                )
                .map_err(|_| stored_data_invalid("invalid_recording"))
            })
            .collect()
    }

    async fn search_summaries(
        &mut self,
        filter: &MusicAlbumFilter,
    ) -> Result<Vec<MusicAlbum>, RepositoryError> {
        let mut builder = QueryBuilder::<Sqlite>::new(
            "SELECT
                music_album.music_album_id,
                music_album.name,
                music_album.release_date,
                music_album.production_type,
                music_album.cover_image_id,
                music_album.music_group_id,
                COALESCE((
                    SELECT GROUP_CONCAT(genre_id, ',')
                    FROM (
                        SELECT genre_id
                        FROM music_album_genre
                        WHERE music_album_genre.music_album_id = music_album.music_album_id
                        ORDER BY genre_id
                    )
                ), '') AS genres
            FROM music_album",
        );
        let mut first = true;

        if let Some(id) = filter.id {
            push_filter(
                &mut first,
                &mut builder,
                "music_album.music_album_id = ",
                id,
            );
        }
        if let Some(music_group_id) = filter.music_group_id {
            push_filter(
                &mut first,
                &mut builder,
                "music_album.music_group_id = ",
                music_group_id,
            );
        }
        if let Some(name) = filter.name.as_deref() {
            push_filter(&mut first, &mut builder, "music_album.name = ", name);
        }
        if let Some(audio_id) = filter.audio_id {
            if first {
                builder.push(" WHERE ");
            } else {
                builder.push(" AND ");
            }
            builder.push(
                "EXISTS (
                    SELECT 1
                    FROM music_medium
                    JOIN music_track
                        ON music_track.music_medium_id = music_medium.music_medium_id
                    JOIN music_recording
                        ON music_recording.music_recording_id = music_track.music_recording_id
                    WHERE music_medium.music_album_id = music_album.music_album_id
                      AND music_recording.audio_id = ",
            );
            builder.push_bind(audio_id);
            builder.push(")");
        }
        builder.push(" ORDER BY music_album.music_album_id");

        let rows = builder
            .build_query_as::<MusicAlbumSummaryRow>()
            .fetch_all(&mut **self.transaction)
            .await?;

        rows.iter().map(summary_album).collect()
    }
}

#[derive(Debug, sqlx::FromRow)]
struct RecordingSearchRow {
    audio_id: NumericID,
    file_id: NumericID,
    isrc_code: Option<String>,
    music_recording_id: NumericID,
    name: Option<String>,
    track_index: Option<i64>,
}

fn summary_album(row: &MusicAlbumSummaryRow) -> Result<MusicAlbum, RepositoryError> {
    MusicAlbum::try_new(
        row.music_album_id,
        row.name.clone(),
        row.release_date,
        row.production_type
            .as_deref()
            .and_then(ProductionType::from_wire),
        row.genres
            .split(',')
            .filter(|genre| !genre.is_empty())
            .map(str::to_owned)
            .collect(),
        row.music_group_id,
        None,
        row.cover_image_id,
        Vec::new(),
    )
    .map_err(|_| stored_data_invalid("invalid_album"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::outbound::sqlx::test_helpers::begin_transaction;
    use crate::infrastructure::outbound::sqlx::test_helpers::*;
    use rstest::rstest;
    use std::error::Error;
    use tracing_test::traced_test;

    async fn search_seeded(
        repository: &mut SqlxMusicAlbumRepository<'_>,
        filter: &MusicAlbumFilter,
    ) -> Result<Vec<MusicAlbum>, RepositoryError> {
        Ok(repository
            .search(filter)
            .await?
            .into_iter()
            .filter(|album| album.id() != 0)
            .collect())
    }

    fn medium_index(recording: &MusicRecording) -> Option<u8> {
        recording.index().medium_index()
    }

    async fn load_album(
        repository: &mut SqlxMusicAlbumRepository<'_>,
        id: i64,
    ) -> Result<MusicAlbum, Box<dyn Error>> {
        repository
            .search(&MusicAlbumFilter {
                id: Some(id),
                ..MusicAlbumFilter::default()
            })
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| "the album must still exist".into())
    }

    async fn load_recording(
        repository: &mut SqlxMusicAlbumRepository<'_>,
        id: i64,
    ) -> Result<MusicRecording, Box<dyn Error>> {
        repository
            .search_recordings(&MusicRecordingFilter {
                id: Some(id),
                ..MusicRecordingFilter::default()
            })
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| "the recording must still exist".into())
    }

    fn placed(
        recording: &MusicRecording,
        track_index: u8,
    ) -> Result<MusicRecording, Box<dyn Error>> {
        Ok(MusicRecording::try_new(
            recording.id(),
            recording.name().map(str::to_owned),
            recording.isrc_code().map(str::to_owned),
            recording.audio_id(),
            recording.file_id(),
            recording.music_group_ids().map(<[_]>::to_vec),
            TrackIndex::MediumIndex(track_index),
        )?)
    }

    fn with_mediums(
        album: &MusicAlbum,
        mediums: Vec<MusicMedium>,
    ) -> Result<MusicAlbum, Box<dyn Error>> {
        Ok(MusicAlbum::try_new(
            album.id(),
            album.name().to_owned(),
            album.release_date(),
            album.production_type(),
            album.genre_ids().to_vec(),
            album.music_group_id(),
            album.music_group_ids().map(<[_]>::to_vec),
            album.cover_image_id(),
            mediums,
        )?)
    }

    #[tokio::test]
    async fn search_returns_albums_with_genres_and_their_ordered_tracks()
    -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "a.mp3").await?;
        seed_file_v2(&mut transaction, 11, 1, "b.mp3").await?;
        seed_audio(&mut transaction, 20, 10, "a.mp3").await?;
        seed_audio(&mut transaction, 21, 11, "b.mp3").await?;
        seed_recording(&mut transaction, 30, Some("So What"), 20).await?;
        seed_recording(&mut transaction, 31, Some("Blue in Green"), 21).await?;
        seed_album(&mut transaction, 1, "Kind of Blue", Some("STUDIO")).await?;
        seed_album(&mut transaction, 2, "Sketches", None).await?;
        seed_genre(&mut transaction, "JAZZ").await?;
        seed_genre(&mut transaction, "BLUES").await?;
        seed_album_genre(&mut transaction, 1, "JAZZ").await?;
        seed_album_genre(&mut transaction, 1, "BLUES").await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        seed_track(&mut transaction, 51, 40, 31, 2).await?;
        seed_track(&mut transaction, 50, 40, 30, 1).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums = search_seeded(&mut repository, &MusicAlbumFilter::default()).await?;

        // Assert
        assert_eq!(albums.len(), 2, "every album must be returned");
        let first = albums.first().ok_or("the first album must be found")?;
        assert_eq!(first.id(), 1);
        assert_eq!(first.name(), "Kind of Blue");
        assert_eq!(first.production_type(), Some(ProductionType::Studio));
        assert_eq!(first.genre_ids(), ["BLUES", "JAZZ"]);
        let medium = first
            .mediums()
            .first()
            .ok_or("the album's medium must be hydrated")?;
        assert_eq!(medium.index(), MediumIndex::Cd(1));
        let titles: Vec<_> = medium
            .tracks()
            .iter()
            .filter_map(MusicRecording::name)
            .collect();
        assert_eq!(
            titles,
            vec!["So What", "Blue in Green"],
            "the medium's tracks must be in play order"
        );
        let first_track = medium
            .tracks()
            .first()
            .ok_or("the first track must be found")?;
        assert_eq!(medium_index(first_track), Some(1));
        assert_eq!(first_track.file_id(), 10);
        let second_track = medium
            .tracks()
            .get(1)
            .ok_or("the second track must be found")?;
        assert_eq!(medium_index(second_track), Some(2));
        let second = albums.get(1).ok_or("the second album must be found")?;
        assert_eq!(second.id(), 2);
        assert_eq!(second.production_type(), None);
        assert!(
            second.mediums().is_empty(),
            "an album without a medium must report no medium"
        );
        assert!(second.genre_ids().is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn search_summaries_returns_the_albums_without_their_mediums()
    -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "a.mp3").await?;
        seed_audio(&mut transaction, 20, 10, "a.mp3").await?;
        seed_recording(&mut transaction, 30, Some("So What"), 20).await?;
        seed_album(&mut transaction, 1, "Kind of Blue", Some("STUDIO")).await?;
        seed_album(&mut transaction, 2, "Sketches", None).await?;
        seed_genre(&mut transaction, "JAZZ").await?;
        seed_album_genre(&mut transaction, 1, "JAZZ").await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        seed_track(&mut transaction, 50, 40, 30, 1).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums: Vec<_> = repository
            .search_summaries(&MusicAlbumFilter::default())
            .await?
            .into_iter()
            .filter(|album| album.id() != 0)
            .collect();

        // Assert
        assert_eq!(albums.len(), 2, "every album must be returned");
        let first = albums.first().ok_or("the first album must be found")?;
        assert_eq!(first.id(), 1);
        assert_eq!(first.name(), "Kind of Blue");
        assert_eq!(first.production_type(), Some(ProductionType::Studio));
        assert_eq!(first.genre_ids(), ["JAZZ"]);
        assert!(
            first.mediums().is_empty(),
            "a summary carries no medium: the caller counts the page"
        );
        Ok(())
    }

    #[tokio::test]
    async fn search_summaries_forwards_the_name_filter() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_album(&mut transaction, 2, "Sketches", None).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums = repository
            .search_summaries(&MusicAlbumFilter {
                name: Some("Sketches".to_owned()),
                ..MusicAlbumFilter::default()
            })
            .await?;

        // Assert
        assert_eq!(
            albums.iter().map(MusicAlbum::id).collect::<Vec<_>>(),
            vec![2],
            "only the named album may be returned"
        );
        Ok(())
    }

    #[rstest]
    #[case::every_requested_row(&[1, 2, 3], &[(1, MediumIndex::Cd(1), 2), (1, MediumIndex::Cd(2), 0), (2, MediumIndex::Cd(1), 1)])]
    #[case::album_without_medium(&[3], &[])]
    #[case::unknown_album(&[999], &[])]
    #[case::empty_page(&[], &[])]
    #[tokio::test]
    async fn count_tracks_by_album_counts_only_the_requested_rows(
        #[case] album_ids: &[NumericID],
        #[case] expected: &[(NumericID, MediumIndex, u64)],
    ) -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "a.mp3").await?;
        seed_file_v2(&mut transaction, 11, 1, "b.mp3").await?;
        seed_file_v2(&mut transaction, 12, 1, "c.mp3").await?;
        seed_audio(&mut transaction, 20, 10, "a.mp3").await?;
        seed_audio(&mut transaction, 21, 11, "b.mp3").await?;
        seed_audio(&mut transaction, 22, 12, "c.mp3").await?;
        seed_recording(&mut transaction, 30, Some("So What"), 20).await?;
        seed_recording(&mut transaction, 31, Some("Blue in Green"), 21).await?;
        seed_recording(&mut transaction, 32, Some("Flamenco Sketches"), 22).await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_album(&mut transaction, 2, "Sketches", None).await?;
        seed_album(&mut transaction, 3, "Silent", None).await?;
        seed_medium(&mut transaction, 40, 1, 2).await?;
        seed_medium(&mut transaction, 41, 1, 1).await?;
        seed_medium(&mut transaction, 42, 2, 1).await?;
        seed_track(&mut transaction, 50, 41, 30, 1).await?;
        seed_track(&mut transaction, 51, 41, 31, 2).await?;
        seed_track(&mut transaction, 52, 42, 32, 1).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let counts = repository.count_tracks_by_album(album_ids).await?;

        // Assert
        assert_eq!(
            counts, expected,
            "each medium counts its own tracks, and an unrequested album is absent"
        );
        Ok(())
    }

    #[tokio::test]
    async fn search_returns_every_medium_of_an_album_in_index_order() -> Result<(), Box<dyn Error>>
    {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "a.mp3").await?;
        seed_file_v2(&mut transaction, 11, 1, "b.mp3").await?;
        seed_audio(&mut transaction, 20, 10, "a.mp3").await?;
        seed_audio(&mut transaction, 21, 11, "b.mp3").await?;
        seed_recording(&mut transaction, 30, Some("First"), 20).await?;
        seed_recording(&mut transaction, 31, Some("Second"), 21).await?;
        seed_album(&mut transaction, 1, "Double Album", None).await?;
        seed_medium(&mut transaction, 40, 1, 2).await?;
        seed_medium(&mut transaction, 41, 1, 1).await?;
        seed_track(&mut transaction, 50, 40, 30, 1).await?;
        seed_track(&mut transaction, 51, 41, 31, 1).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums = search_seeded(&mut repository, &MusicAlbumFilter::default()).await?;

        // Assert
        let album = albums.first().ok_or("the album must be found")?;
        let indexes: Vec<_> = album
            .mediums()
            .iter()
            .map(|medium| medium.index().index())
            .collect();
        assert_eq!(indexes, vec![1, 2], "mediums must be ordered by index");
        let titles: Vec<_> = album
            .mediums()
            .iter()
            .flat_map(MusicMedium::tracks)
            .filter_map(MusicRecording::name)
            .collect();
        assert_eq!(titles, vec!["Second", "First"]);
        Ok(())
    }

    #[tokio::test]
    async fn seeding_rejects_two_medium_placements_of_one_recording() -> Result<(), Box<dyn Error>>
    {
        // Arrange: one recording placed twice in one medium.
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "a.mp3").await?;
        seed_audio(&mut transaction, 20, 10, "a.mp3").await?;
        seed_recording(&mut transaction, 30, Some("Reprise"), 20).await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        seed_track(&mut transaction, 50, 40, 30, 1).await?;

        // Act: a recording has one medium placement at most.
        let second = seed_track(&mut transaction, 51, 40, 30, 2).await;

        // Assert
        assert!(
            second.is_err(),
            "the partial unique index must refuse a second medium placement"
        );
        Ok(())
    }

    #[tokio::test]
    async fn search_filters_by_name_and_identifier() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_album(&mut transaction, 2, "Sketches", None).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let by_name = repository
            .search(&MusicAlbumFilter {
                name: Some("Sketches".to_owned()),
                ..MusicAlbumFilter::default()
            })
            .await?;
        let by_id = repository
            .search(&MusicAlbumFilter {
                id: Some(1),
                ..MusicAlbumFilter::default()
            })
            .await?;

        // Assert
        assert_eq!(by_name.len(), 1);
        assert_eq!(by_name.first().map(MusicAlbum::id), Some(2));
        assert_eq!(by_id.len(), 1);
        assert_eq!(by_id.first().map(MusicAlbum::name), Some("Kind of Blue"));
        Ok(())
    }

    #[tokio::test]
    async fn search_projects_the_cover_image() -> Result<(), Box<dyn Error>> {
        // Arrange: one covered album and one without artwork.
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        sqlx::query(
            "INSERT INTO file (file_id, path, user_id, is_public, mime_type_id, size_bytes, modified_at, origin, integrity_hash)
             VALUES (12, '12.png', 1, 0, 'image/png', 1024, '2026-10-06 00:00:00', 'UPLOADED', ?1)",
        )
        .bind(format!("{:064x}", 12i64))
        .execute(&mut *transaction)
        .await?;
        seed_image(&mut transaction, 12, 12).await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_album(&mut transaction, 2, "Sketches", None).await?;
        sqlx::query("UPDATE music_album SET cover_image_id = 12 WHERE music_album_id = 1")
            .execute(&mut *transaction)
            .await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums = search_seeded(&mut repository, &MusicAlbumFilter::default()).await?;

        // Assert
        let covered = albums.first().ok_or("the covered album must be found")?;
        assert_eq!(covered.cover_image_id(), Some(12));
        let uncovered = albums.get(1).ok_or("the uncovered album must be found")?;
        assert_eq!(uncovered.cover_image_id(), None);
        Ok(())
    }

    #[tokio::test]
    async fn search_projects_the_music_group() -> Result<(), Box<dyn Error>> {
        // Arrange: an album in a group other than the seeded bucket's.
        let mut transaction = begin_transaction().await?;
        sqlx::query("INSERT INTO music_group (music_group_id, stage_name) VALUES (5, 'Group')")
            .execute(&mut *transaction)
            .await?;
        sqlx::query(
            "INSERT INTO music_album (music_album_id, name, release_date, production_type, music_group_id)
             VALUES (1, 'Kind of Blue', '1959-08-17', NULL, 5)",
        )
        .execute(&mut *transaction)
        .await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums = search_seeded(&mut repository, &MusicAlbumFilter::default()).await?;

        // Assert
        let album = albums.first().ok_or("the album must be found")?;
        assert_eq!(album.music_group_id(), 5);
        Ok(())
    }

    #[tokio::test]
    async fn search_projects_an_album_without_a_release_date() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        sqlx::query(
            "INSERT INTO music_album (music_album_id, name, release_date, production_type, music_group_id)
             VALUES (1, 'Undated', NULL, NULL, 0)",
        )
        .execute(&mut *transaction)
        .await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums = search_seeded(&mut repository, &MusicAlbumFilter::default()).await?;

        // Assert
        let album = albums.first().ok_or("the album must be found")?;
        assert_eq!(album.release_date(), None);
        Ok(())
    }

    #[tokio::test]
    async fn search_reads_a_digital_medium() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_album(&mut transaction, 1, "Digital", None).await?;
        sqlx::query(
            "INSERT INTO music_medium (music_medium_id, music_album_id, type, medium_index)
             VALUES (40, 1, 'DIGITAL', 1)",
        )
        .execute(&mut *transaction)
        .await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums = search_seeded(&mut repository, &MusicAlbumFilter::default()).await?;

        // Assert
        let medium = albums
            .first()
            .and_then(|album| album.mediums().first())
            .ok_or("the digital medium must be hydrated")?;
        assert_eq!(medium.index(), MediumIndex::Digital(1));
        assert_eq!(medium.index().as_wire(), "DIGITAL");
        Ok(())
    }

    #[tokio::test]
    async fn search_reads_a_multi_disc_compact_disc_release() -> Result<(), Box<dyn Error>> {
        // Arrange: a release with one CD per reported position.
        let mut transaction = begin_transaction().await?;
        seed_album(&mut transaction, 1, "Double CD", None).await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        seed_medium(&mut transaction, 41, 1, 2).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums = search_seeded(&mut repository, &MusicAlbumFilter::default()).await?;

        // Assert
        let indexes: Vec<_> = albums
            .first()
            .ok_or("the album must be found")?
            .mediums()
            .iter()
            .map(MusicMedium::index)
            .collect();
        assert_eq!(indexes, vec![MediumIndex::Cd(1), MediumIndex::Cd(2)]);
        Ok(())
    }

    #[tokio::test]
    async fn search_returns_the_unknown_bucket() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums = repository.search(&MusicAlbumFilter::default()).await?;

        // Assert
        let bucket = albums.first().ok_or("the bucket must be found")?;
        assert_eq!(bucket.id(), 0);
        assert_eq!(bucket.name(), "Unknown");
        assert_eq!(bucket.music_group_id(), 0);
        assert_eq!(bucket.release_date(), None);
        assert_eq!(bucket.genre_ids(), ["UNKNOWN"]);
        let medium = bucket
            .mediums()
            .first()
            .ok_or("the bucket medium is seeded")?;
        assert_eq!(medium.index(), MediumIndex::Digital(1));
        assert!(medium.tracks().is_empty(), "the bucket medium starts empty");
        Ok(())
    }

    #[tokio::test]
    async fn search_returns_albums_ordered_by_identifier() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_album(&mut transaction, 3, "Third", None).await?;
        seed_album(&mut transaction, 1, "First", None).await?;
        seed_album(&mut transaction, 2, "Second", None).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums = search_seeded(&mut repository, &MusicAlbumFilter::default()).await?;

        // Assert
        let ids: Vec<_> = albums.iter().map(MusicAlbum::id).collect();
        assert_eq!(ids, vec![1, 2, 3]);
        Ok(())
    }

    #[tokio::test]
    async fn search_returns_empty_for_unknown_name() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums = repository
            .search(&MusicAlbumFilter {
                name: Some("absent".to_owned()),
                ..MusicAlbumFilter::default()
            })
            .await?;

        // Assert
        assert!(albums.is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn search_maps_a_stored_production_type_outside_the_list_to_none()
    -> Result<(), Box<dyn Error>> {
        // Arrange: the check constraint admits only the known tokens, so the
        let mut transaction = begin_transaction().await?;
        sqlx::query("PRAGMA ignore_check_constraints = ON")
            .execute(&mut *transaction)
            .await?;
        seed_album(&mut transaction, 1, "Mystery", Some("BOGUS")).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums = search_seeded(&mut repository, &MusicAlbumFilter::default()).await?;

        // Assert
        assert_eq!(
            albums.first().map(MusicAlbum::production_type),
            Some(None),
            "an unmapped stored token must be reported as an absent production type"
        );
        Ok(())
    }

    #[tokio::test]
    async fn search_reports_a_medium_that_holds_no_track() -> Result<(), Box<dyn Error>> {
        // Arrange: a medium may sequence no recording yet.
        let mut transaction = begin_transaction().await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums = search_seeded(&mut repository, &MusicAlbumFilter::default()).await?;

        // Assert
        let album = albums.first().ok_or("the album must be found")?;
        let medium = album.mediums().first().ok_or("the medium must be found")?;
        assert_eq!(medium.index(), MediumIndex::Cd(1));
        assert!(
            medium.tracks().is_empty(),
            "a medium without a track holds none"
        );
        Ok(())
    }

    #[tokio::test]
    async fn search_excludes_a_playlist_attached_recording() -> Result<(), Box<dyn Error>> {
        // Arrange: the recording is sequenced by a playlist, not by a medium.
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "a.mp3").await?;
        seed_audio(&mut transaction, 20, 10, "a.mp3").await?;
        seed_recording(&mut transaction, 30, Some("So What"), 20).await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        seed_playlist_v2(&mut transaction, 1, "Mix", 1).await?;
        sqlx::query(
            "INSERT INTO music_track (
                music_track_id, track_index, music_playlist_id, music_medium_id, music_recording_id
             )
             VALUES (60, 1, 1, NULL, 30)",
        )
        .execute(&mut *transaction)
        .await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums = search_seeded(&mut repository, &MusicAlbumFilter::default()).await?;

        // Assert
        let medium = albums
            .first()
            .and_then(|album| album.mediums().first())
            .ok_or("the album's medium must be hydrated")?;
        assert!(
            medium.tracks().is_empty(),
            "a playlist-attached row must not reach the album's medium"
        );
        Ok(())
    }

    #[tokio::test]
    #[traced_test]
    async fn search_rejects_an_unknown_stored_medium_type() -> Result<(), Box<dyn Error>> {
        // Arrange: the stored-type check admits only `CD`, so the defensive
        let mut transaction = begin_transaction().await?;
        seed_album(&mut transaction, 1, "Mystery", None).await?;
        sqlx::query("PRAGMA ignore_check_constraints = ON")
            .execute(&mut *transaction)
            .await?;
        sqlx::query(
            "INSERT INTO music_medium (music_medium_id, music_album_id, type, medium_index)
             VALUES (40, 1, 'VINYL', 1)",
        )
        .execute(&mut *transaction)
        .await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let result = repository.search(&MusicAlbumFilter::default()).await;

        // Assert
        assert!(matches!(
            result,
            Err(RepositoryError::DataIntegrityViolation)
        ));
        logs_assert(|lines| {
            (move |lines: &[&str], reason: &str| -> Result<(), String> {
                let ours: Vec<&str> = lines
                    .iter()
                    .copied()
                    .filter(|line| line.contains("security:"))
                    .collect();
                let warn_count = ours.iter().filter(|line| line.contains("WARN")).count();
                if warn_count != 1 {
                    return Err(format!(
                        "rejected stored data must emit exactly one warn event (found {warn_count})"
                    ));
                }
                if !ours
                    .iter()
                    .any(|line| line.contains("event=\"output_validation_failed\""))
                {
                    return Err("the event must be output_validation_failed".to_owned());
                }
                if !ours
                    .iter()
                    .any(|line| line.contains(&format!("reason=\"{reason}\"")))
                {
                    return Err(format!("the event must carry the stable reason `{reason}`"));
                }
                if ours.iter().any(|line| line.contains("VINYL")) {
                    return Err("the event must not carry the stored value".to_owned());
                }
                if ours.iter().any(|line| line.contains("sqlx")) {
                    return Err("the event must not carry the sqlx detail".to_owned());
                }
                Ok(())
            })(lines, "unknown_medium_type")
        });
        Ok(())
    }

    #[tokio::test]
    #[traced_test]
    async fn search_rejects_an_out_of_range_medium_index() -> Result<(), Box<dyn Error>> {
        // Arrange: the range check is probed by relaxing it for this seed.
        let mut transaction = begin_transaction().await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        sqlx::query("PRAGMA ignore_check_constraints = ON")
            .execute(&mut *transaction)
            .await?;
        seed_medium(&mut transaction, 40, 1, 256).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let result = repository.search(&MusicAlbumFilter::default()).await;

        // Assert
        assert!(matches!(
            result,
            Err(RepositoryError::DataIntegrityViolation)
        ));
        logs_assert(|lines| {
            (move |lines: &[&str], reason: &str| -> Result<(), String> {
                let ours: Vec<&str> = lines
                    .iter()
                    .copied()
                    .filter(|line| line.contains("security:"))
                    .collect();
                let warn_count = ours.iter().filter(|line| line.contains("WARN")).count();
                if warn_count != 1 {
                    return Err(format!(
                        "rejected stored data must emit exactly one warn event (found {warn_count})"
                    ));
                }
                if !ours
                    .iter()
                    .any(|line| line.contains("event=\"output_validation_failed\""))
                {
                    return Err("the event must be output_validation_failed".to_owned());
                }
                if !ours
                    .iter()
                    .any(|line| line.contains(&format!("reason=\"{reason}\"")))
                {
                    return Err(format!("the event must carry the stable reason `{reason}`"));
                }
                if ours.iter().any(|line| line.contains("VINYL")) {
                    return Err("the event must not carry the stored value".to_owned());
                }
                if ours.iter().any(|line| line.contains("sqlx")) {
                    return Err("the event must not carry the sqlx detail".to_owned());
                }
                Ok(())
            })(lines, "medium_index_out_of_range")
        });
        Ok(())
    }

    #[tokio::test]
    #[traced_test]
    async fn search_rejects_an_out_of_range_track_index() -> Result<(), Box<dyn Error>> {
        // Arrange: the medium range check is probed by relaxing it for this seed.
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "a.mp3").await?;
        seed_audio(&mut transaction, 20, 10, "a.mp3").await?;
        seed_recording(&mut transaction, 30, Some("So What"), 20).await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        sqlx::query("PRAGMA ignore_check_constraints = ON")
            .execute(&mut *transaction)
            .await?;
        seed_track(&mut transaction, 50, 40, 30, 256).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let result = repository.search(&MusicAlbumFilter::default()).await;

        // Assert
        assert!(matches!(
            result,
            Err(RepositoryError::DataIntegrityViolation)
        ));
        logs_assert(|lines| {
            (move |lines: &[&str], reason: &str| -> Result<(), String> {
                let ours: Vec<&str> = lines
                    .iter()
                    .copied()
                    .filter(|line| line.contains("security:"))
                    .collect();
                let warn_count = ours.iter().filter(|line| line.contains("WARN")).count();
                if warn_count != 1 {
                    return Err(format!(
                        "rejected stored data must emit exactly one warn event (found {warn_count})"
                    ));
                }
                if !ours
                    .iter()
                    .any(|line| line.contains("event=\"output_validation_failed\""))
                {
                    return Err("the event must be output_validation_failed".to_owned());
                }
                if !ours
                    .iter()
                    .any(|line| line.contains(&format!("reason=\"{reason}\"")))
                {
                    return Err(format!("the event must carry the stable reason `{reason}`"));
                }
                if ours.iter().any(|line| line.contains("VINYL")) {
                    return Err("the event must not carry the stored value".to_owned());
                }
                if ours.iter().any(|line| line.contains("sqlx")) {
                    return Err("the event must not carry the sqlx detail".to_owned());
                }
                Ok(())
            })(lines, "track_index_out_of_range")
        });
        Ok(())
    }

    #[tokio::test]
    #[traced_test]
    async fn search_rejects_a_recording_whose_stored_isrc_code_is_malformed()
    -> Result<(), Box<dyn Error>> {
        // Arrange: `music_recording.isrc_code` is `VARCHAR(12)` with only a
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "a.mp3").await?;
        seed_audio(&mut transaction, 20, 10, "a.mp3").await?;
        seed_recording(&mut transaction, 30, Some("So What"), 20).await?;
        sqlx::query("UPDATE music_recording SET isrc_code = 'SHORT' WHERE music_recording_id = 30")
            .execute(&mut *transaction)
            .await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        seed_track(&mut transaction, 50, 40, 30, 1).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let result = repository.search(&MusicAlbumFilter::default()).await;

        // Assert
        assert!(matches!(
            result,
            Err(RepositoryError::DataIntegrityViolation)
        ));
        logs_assert(|lines| {
            (move |lines: &[&str], reason: &str| -> Result<(), String> {
                let ours: Vec<&str> = lines
                    .iter()
                    .copied()
                    .filter(|line| line.contains("security:"))
                    .collect();
                let warn_count = ours.iter().filter(|line| line.contains("WARN")).count();
                if warn_count != 1 {
                    return Err(format!(
                        "rejected stored data must emit exactly one warn event (found {warn_count})"
                    ));
                }
                if !ours
                    .iter()
                    .any(|line| line.contains("event=\"output_validation_failed\""))
                {
                    return Err("the event must be output_validation_failed".to_owned());
                }
                if !ours
                    .iter()
                    .any(|line| line.contains(&format!("reason=\"{reason}\"")))
                {
                    return Err(format!("the event must carry the stable reason `{reason}`"));
                }
                if ours.iter().any(|line| line.contains("VINYL")) {
                    return Err("the event must not carry the stored value".to_owned());
                }
                if ours.iter().any(|line| line.contains("sqlx")) {
                    return Err("the event must not carry the sqlx detail".to_owned());
                }
                Ok(())
            })(lines, "invalid_recording")
        });
        Ok(())
    }

    #[tokio::test]
    #[traced_test]
    async fn search_rejects_a_negative_medium_track_index() -> Result<(), Box<dyn Error>> {
        // Arrange: the medium range check is probed by relaxing it for this seed.
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "a.mp3").await?;
        seed_audio(&mut transaction, 20, 10, "a.mp3").await?;
        seed_recording(&mut transaction, 30, Some("So What"), 20).await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        sqlx::query("PRAGMA ignore_check_constraints = ON")
            .execute(&mut *transaction)
            .await?;
        seed_track(&mut transaction, 50, 40, 30, -1).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let result = repository.search(&MusicAlbumFilter::default()).await;

        // Assert
        assert!(matches!(
            result,
            Err(RepositoryError::DataIntegrityViolation)
        ));
        logs_assert(|lines| {
            (move |lines: &[&str], reason: &str| -> Result<(), String> {
                let ours: Vec<&str> = lines
                    .iter()
                    .copied()
                    .filter(|line| line.contains("security:"))
                    .collect();
                let warn_count = ours.iter().filter(|line| line.contains("WARN")).count();
                if warn_count != 1 {
                    return Err(format!(
                        "rejected stored data must emit exactly one warn event (found {warn_count})"
                    ));
                }
                if !ours
                    .iter()
                    .any(|line| line.contains("event=\"output_validation_failed\""))
                {
                    return Err("the event must be output_validation_failed".to_owned());
                }
                if !ours
                    .iter()
                    .any(|line| line.contains(&format!("reason=\"{reason}\"")))
                {
                    return Err(format!("the event must carry the stable reason `{reason}`"));
                }
                if ours.iter().any(|line| line.contains("VINYL")) {
                    return Err("the event must not carry the stored value".to_owned());
                }
                if ours.iter().any(|line| line.contains("sqlx")) {
                    return Err("the event must not carry the sqlx detail".to_owned());
                }
                Ok(())
            })(lines, "track_index_out_of_range")
        });
        Ok(())
    }

    #[tokio::test]
    #[traced_test]
    async fn search_rejects_an_album_whose_stored_name_is_invalid() -> Result<(), Box<dyn Error>> {
        // Arrange: `music_album.name` has no non-empty check, so the domain
        let mut transaction = begin_transaction().await?;
        seed_album(&mut transaction, 1, "", None).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let result = repository.search(&MusicAlbumFilter::default()).await;

        // Assert
        assert!(matches!(
            result,
            Err(RepositoryError::DataIntegrityViolation)
        ));
        logs_assert(|lines| {
            (move |lines: &[&str], reason: &str| -> Result<(), String> {
                let ours: Vec<&str> = lines
                    .iter()
                    .copied()
                    .filter(|line| line.contains("security:"))
                    .collect();
                let warn_count = ours.iter().filter(|line| line.contains("WARN")).count();
                if warn_count != 1 {
                    return Err(format!(
                        "rejected stored data must emit exactly one warn event (found {warn_count})"
                    ));
                }
                if !ours
                    .iter()
                    .any(|line| line.contains("event=\"output_validation_failed\""))
                {
                    return Err("the event must be output_validation_failed".to_owned());
                }
                if !ours
                    .iter()
                    .any(|line| line.contains(&format!("reason=\"{reason}\"")))
                {
                    return Err(format!("the event must carry the stable reason `{reason}`"));
                }
                if ours.iter().any(|line| line.contains("VINYL")) {
                    return Err("the event must not carry the stored value".to_owned());
                }
                if ours.iter().any(|line| line.contains("sqlx")) {
                    return Err("the event must not carry the sqlx detail".to_owned());
                }
                Ok(())
            })(lines, "invalid_album")
        });
        Ok(())
    }

    #[tokio::test]
    async fn search_uses_the_track_index_as_the_occurrence_address() -> Result<(), Box<dyn Error>> {
        // Arrange: two recordings on one medium, with a gap left by the index.
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "a.mp3").await?;
        seed_file_v2(&mut transaction, 11, 1, "b.mp3").await?;
        seed_audio(&mut transaction, 20, 10, "a.mp3").await?;
        seed_audio(&mut transaction, 21, 11, "b.mp3").await?;
        seed_recording(&mut transaction, 30, Some("One"), 20).await?;
        seed_recording(&mut transaction, 31, Some("Three"), 21).await?;
        seed_album(&mut transaction, 1, "Gapped", None).await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        seed_track(&mut transaction, 50, 40, 30, 1).await?;
        seed_track(&mut transaction, 51, 40, 31, 3).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums = search_seeded(&mut repository, &MusicAlbumFilter::default()).await?;

        // Assert
        let tracks = albums
            .first()
            .and_then(|album| album.mediums().first())
            .map(MusicMedium::tracks)
            .ok_or("the medium's tracks must be hydrated")?;
        let indexes: Vec<_> = tracks.iter().filter_map(medium_index).collect();
        assert_eq!(indexes, vec![1, 3], "a removed track leaves its gap");
        Ok(())
    }

    #[tokio::test]
    async fn search_maps_a_playlist_recording_with_a_playlist_index() -> Result<(), Box<dyn Error>>
    {
        // Arrange: the playlist placement is excluded from the album read, but
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "a.mp3").await?;
        seed_audio(&mut transaction, 20, 10, "a.mp3").await?;
        seed_recording(&mut transaction, 30, Some("So What"), 20).await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums = search_seeded(&mut repository, &MusicAlbumFilter::default()).await?;

        // Assert
        let medium = albums
            .first()
            .and_then(|album| album.mediums().first())
            .ok_or("the medium must be hydrated")?;
        assert_eq!(medium.index(), MediumIndex::Cd(1));
        assert!(medium.tracks().is_empty());
        assert_eq!(TrackIndex::PlaylistIndex(7).playlist_index(), Some(7));
        assert_eq!(TrackIndex::MediumIndex(2).medium_index(), Some(2));
        Ok(())
    }

    #[tokio::test]
    async fn create_inserts_the_album_and_its_genres() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);
        let album = MusicAlbum::try_new(
            0,
            "Kind of Blue".to_owned(),
            None,
            Some(ProductionType::Studio),
            vec!["jazz".to_owned()],
            0,
            None,
            None,
            Vec::new(),
        )?;

        // Act
        let stored = repository.create(album).await?;

        // Assert
        assert_ne!(stored.id(), 0, "the repository assigns a fresh identity");
        assert_eq!(stored.name(), "Kind of Blue");
        assert_eq!(
            stored.genre_ids(),
            ["JAZZ"],
            "the genre link uses the stored uppercase vocabulary"
        );
        Ok(())
    }

    #[tokio::test]
    async fn create_rejects_a_duplicate_identity() -> Result<(), Box<dyn Error>> {
        // Arrange: the identity already exists.
        let mut transaction = begin_transaction().await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);
        let album = MusicAlbum::try_new(
            0,
            "Kind of Blue".to_owned(),
            None,
            None,
            Vec::new(),
            0,
            None,
            None,
            Vec::new(),
        )?;

        // Act
        let result = repository.create(album).await;

        // Assert
        assert!(matches!(result, Err(RepositoryError::AlreadyExist)));
        Ok(())
    }

    #[tokio::test]
    async fn save_updates_the_album_and_replaces_its_genres() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_genre(&mut transaction, "JAZZ").await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_album_genre(&mut transaction, 1, "JAZZ").await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);
        let updated = MusicAlbum::try_new(
            1,
            "Kind of Blue (Remastered)".to_owned(),
            None,
            Some(ProductionType::Studio),
            vec!["BLUES".to_owned()],
            0,
            None,
            None,
            Vec::new(),
        )?;

        // Act
        let stored = repository.save(updated).await?;

        // Assert
        assert_eq!(stored.name(), "Kind of Blue (Remastered)");
        assert_eq!(stored.genre_ids(), ["BLUES"]);
        Ok(())
    }

    #[tokio::test]
    async fn save_inserts_an_unknown_album() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);
        let album = MusicAlbum::try_new(
            404,
            "Absent Album".to_owned(),
            None,
            None,
            Vec::new(),
            0,
            None,
            None,
            Vec::new(),
        )?;

        // Act
        let stored = repository.save(album).await?;

        // Assert: save upserts, so an unknown identifier is inserted.
        assert_eq!(stored.id(), 404);
        assert_eq!(stored.name(), "Absent Album");
        Ok(())
    }

    #[tokio::test]
    async fn save_medium_creates_then_retypes_and_keeps_the_tracks() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "a.mp3").await?;
        seed_audio(&mut transaction, 20, 10, "a.mp3").await?;
        seed_recording(&mut transaction, 30, Some("So What"), 20).await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;

        // Act: create the medium, then retype it.
        let created = {
            let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);
            repository
                .save_medium(1, MusicMedium::new(MediumIndex::Cd(1), Vec::new()))
                .await?
        };
        let medium_id = sqlx::query_scalar::<_, i64>(
            "SELECT music_medium_id
             FROM music_medium
             WHERE music_album_id = 1 AND medium_index = 1",
        )
        .fetch_one(&mut *transaction)
        .await?;
        seed_track(&mut transaction, 50, medium_id, 30, 1).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);
        let retyped = repository
            .save_medium(1, MusicMedium::new(MediumIndex::Digital(1), Vec::new()))
            .await?;

        // Assert
        let stored_created = created.ok_or("the album must be found")?;
        assert_eq!(stored_created.index(), MediumIndex::Cd(1));
        let stored_retyped = retyped.ok_or("the album must be found")?;
        assert_eq!(stored_retyped.index(), MediumIndex::Digital(1));
        assert_eq!(stored_retyped.tracks().len(), 1);
        Ok(())
    }

    #[tokio::test]
    async fn save_medium_reports_an_unknown_album_as_none() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let written = repository
            .save_medium(404, MusicMedium::new(MediumIndex::Cd(1), Vec::new()))
            .await?;

        // Assert
        assert!(written.is_none());
        Ok(())
    }

    #[tokio::test]
    async fn save_medium_moves_the_recording_between_mediums() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "a.mp3").await?;
        seed_audio(&mut transaction, 20, 10, "a.mp3").await?;
        seed_recording(&mut transaction, 30, Some("So What"), 20).await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        seed_medium(&mut transaction, 41, 1, 2).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);
        let recording = load_recording(&mut repository, 30).await?;

        // Act
        let first = repository
            .save_medium(
                1,
                MusicMedium::new(MediumIndex::Cd(1), vec![placed(&recording, 1)?]),
            )
            .await?;
        let placed_elsewhere = repository
            .search_recordings(&MusicRecordingFilter {
                id: Some(30),
                ..MusicRecordingFilter::default()
            })
            .await?
            .into_iter()
            .next()
            .map(|found| found.index());
        let moved = repository
            .save_medium(
                1,
                MusicMedium::new(MediumIndex::Cd(2), vec![placed(&recording, 1)?]),
            )
            .await?;
        let unchanged = repository
            .save_medium(
                1,
                MusicMedium::new(MediumIndex::Cd(2), vec![placed(&recording, 1)?]),
            )
            .await?;
        let moved_medium: i64 = sqlx::query_scalar(
            "SELECT music_medium_id FROM music_track WHERE music_recording_id = 30",
        )
        .fetch_one(&mut *transaction)
        .await?;

        // Assert
        assert_eq!(
            first
                .as_ref()
                .and_then(|medium| medium.tracks().first())
                .map(MusicRecording::index),
            Some(TrackIndex::MediumIndex(1))
        );
        assert_eq!(placed_elsewhere, Some(TrackIndex::MediumIndex(1)));
        assert_eq!(
            moved
                .as_ref()
                .and_then(|medium| medium.tracks().first())
                .map(MusicRecording::index),
            Some(TrackIndex::MediumIndex(1))
        );
        assert_eq!(
            unchanged
                .as_ref()
                .and_then(|medium| medium.tracks().first())
                .map(MusicRecording::id),
            Some(30)
        );
        assert_eq!(moved_medium, 41, "the recording moved to the second medium");
        Ok(())
    }

    #[tokio::test]
    async fn save_medium_reports_an_occupied_destination_as_already_exist()
    -> Result<(), Box<dyn Error>> {
        // Arrange: the destination already holds another recording.
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "a.mp3").await?;
        seed_file_v2(&mut transaction, 11, 1, "b.mp3").await?;
        seed_audio(&mut transaction, 20, 10, "a.mp3").await?;
        seed_audio(&mut transaction, 21, 11, "b.mp3").await?;
        seed_recording(&mut transaction, 30, Some("So What"), 20).await?;
        seed_recording(&mut transaction, 31, Some("Blue in Green"), 21).await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        seed_track(&mut transaction, 50, 40, 30, 1).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);
        let recording = load_recording(&mut repository, 31).await?;

        // Act
        let result = repository
            .save_medium(
                1,
                MusicMedium::new(MediumIndex::Cd(1), vec![placed(&recording, 1)?]),
            )
            .await;

        // Assert: the medium/track-index unique key rejects the occupied slot.
        assert!(matches!(result, Err(RepositoryError::AlreadyExist)));
        Ok(())
    }

    #[tokio::test]
    async fn save_medium_rejects_an_unknown_recording() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);
        let missing = MusicRecording::try_new(
            404,
            Some("Missing".to_owned()),
            None,
            404,
            404,
            None,
            TrackIndex::MediumIndex(1),
        )?;

        // Act: the missing recording violates `fk_music_track_recording`.
        let result = repository
            .save_medium(1, MusicMedium::new(MediumIndex::Cd(1), vec![missing]))
            .await;

        // Assert
        assert!(matches!(
            result,
            Err(RepositoryError::DataIntegrityViolation)
        ));
        Ok(())
    }

    #[tokio::test]
    async fn save_medium_swaps_two_recordings() -> Result<(), Box<dyn Error>> {
        // Arrange: each recording already holds the other's destination.
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "a.mp3").await?;
        seed_file_v2(&mut transaction, 11, 1, "b.mp3").await?;
        seed_audio(&mut transaction, 20, 10, "a.mp3").await?;
        seed_audio(&mut transaction, 21, 11, "b.mp3").await?;
        seed_recording(&mut transaction, 30, Some("So What"), 20).await?;
        seed_recording(&mut transaction, 31, Some("Blue in Green"), 21).await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        seed_track(&mut transaction, 50, 40, 30, 1).await?;
        seed_track(&mut transaction, 51, 40, 31, 2).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);
        let first = load_recording(&mut repository, 30).await?;
        let second = load_recording(&mut repository, 31).await?;

        // Act
        repository
            .save_medium(
                1,
                MusicMedium::new(
                    MediumIndex::Cd(1),
                    vec![placed(&second, 1)?, placed(&first, 2)?],
                ),
            )
            .await?;

        // Assert
        let albums = search_seeded(&mut repository, &MusicAlbumFilter::default()).await?;
        let tracks = albums
            .first()
            .and_then(|album| album.mediums().first())
            .map(MusicMedium::tracks)
            .ok_or("the medium must be hydrated")?;
        assert_eq!(tracks.first().map(MusicRecording::id), Some(31));
        assert_eq!(tracks.get(1).map(MusicRecording::id), Some(30));
        Ok(())
    }

    #[tokio::test]
    async fn save_keeps_a_medium_that_sequences_a_recording() -> Result<(), Box<dyn Error>> {
        // Arrange: medium 2 holds a recording and is outside the new structure.
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "a.mp3").await?;
        seed_audio(&mut transaction, 20, 10, "a.mp3").await?;
        seed_recording(&mut transaction, 30, Some("So What"), 20).await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        seed_medium(&mut transaction, 41, 1, 2).await?;
        seed_track(&mut transaction, 50, 41, 30, 1).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);
        let album = load_album(&mut repository, 1).await?;
        let kept = album
            .mediums()
            .iter()
            .find(|medium| medium.index() == MediumIndex::Cd(2))
            .cloned()
            .ok_or("the kept medium must be hydrated")?;

        // Act
        repository
            .save(with_mediums(
                &album,
                vec![MusicMedium::new(MediumIndex::Digital(1), Vec::new()), kept],
            )?)
            .await?;

        // Assert
        let albums = search_seeded(&mut repository, &MusicAlbumFilter::default()).await?;
        let reloaded = albums.first().ok_or("the album must be found")?;
        let indices: Vec<_> = reloaded.mediums().iter().map(MusicMedium::index).collect();
        assert_eq!(indices, [MediumIndex::Digital(1), MediumIndex::Cd(2)]);
        Ok(())
    }

    #[tokio::test]
    async fn save_removes_an_empty_medium_outside_the_structure() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        seed_medium(&mut transaction, 41, 1, 2).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);
        let album = load_album(&mut repository, 1).await?;

        // Act
        repository
            .save(with_mediums(
                &album,
                vec![MusicMedium::new(MediumIndex::Digital(1), Vec::new())],
            )?)
            .await?;

        // Assert
        let albums = search_seeded(&mut repository, &MusicAlbumFilter::default()).await?;
        let reloaded = albums.first().ok_or("the album must be found")?;
        let indices: Vec<_> = reloaded.mediums().iter().map(MusicMedium::index).collect();
        assert_eq!(indices, [MediumIndex::Digital(1)]);
        Ok(())
    }

    #[tokio::test]
    async fn save_recording_updates_the_name_and_isrc() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "a.mp3").await?;
        seed_audio(&mut transaction, 20, 10, "a.mp3").await?;
        seed_recording(&mut transaction, 30, Some("So What"), 20).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);
        let recording = MusicRecording::try_new(
            30,
            Some("So What (Remastered)".to_owned()),
            Some("USSM15900001".to_owned()),
            20,
            10,
            None,
            TrackIndex::MediumIndex(1),
        )?;

        // Act
        let saved = repository.save_recording(recording).await?;

        // Assert
        let stored = saved.ok_or("the recording must be found")?;
        assert_eq!(stored.name(), Some("So What (Remastered)"));
        assert_eq!(stored.isrc_code(), Some("USSM15900001"));
        Ok(())
    }

    #[tokio::test]
    async fn search_filters_by_music_group() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_album(&mut transaction, 1, "Kind of Blue", None).await?;
        sqlx::query("INSERT INTO music_group (music_group_id, stage_name) VALUES (4, 'The Group')")
            .execute(&mut *transaction)
            .await?;
        sqlx::query(
            "INSERT INTO music_album (music_album_id, name, music_group_id)
             VALUES (2, 'Sketches', 4)",
        )
        .execute(&mut *transaction)
        .await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let albums = repository
            .search(&MusicAlbumFilter {
                music_group_id: Some(4),
                ..MusicAlbumFilter::default()
            })
            .await?;

        // Assert
        assert_eq!(albums.len(), 1);
        assert_eq!(albums.first().map(MusicAlbum::id), Some(2));
        Ok(())
    }

    #[tokio::test]
    async fn search_filters_by_audio_placement() -> Result<(), Box<dyn Error>> {
        // Arrange: recording 50 on audio 30 is placed in album 7's medium.
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "10.mp3").await?;
        seed_audio(&mut transaction, 30, 10, "Track").await?;
        seed_recording(&mut transaction, 50, Some("Track"), 30).await?;
        seed_album(&mut transaction, 7, "Album", None).await?;
        seed_medium(&mut transaction, 70, 7, 0).await?;
        seed_track(&mut transaction, 90, 70, 50, 0).await?;
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);

        // Act
        let found = repository
            .search(&MusicAlbumFilter {
                audio_id: Some(30),
                ..MusicAlbumFilter::default()
            })
            .await?
            .into_iter()
            .next();
        let missing = repository
            .search(&MusicAlbumFilter {
                audio_id: Some(31),
                ..MusicAlbumFilter::default()
            })
            .await?
            .into_iter()
            .next();

        // Assert
        assert_eq!(found.as_ref().map(MusicAlbum::id), Some(7));
        assert!(missing.is_none());
        Ok(())
    }

    #[tokio::test]
    async fn delete_recording_removes_its_placements() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_user(&mut transaction, 1).await?;
        seed_file_v2(&mut transaction, 10, 1, "10.mp3").await?;
        seed_audio(&mut transaction, 30, 10, "Track").await?;
        seed_recording(&mut transaction, 50, Some("Track"), 30).await?;
        seed_album(&mut transaction, 7, "Album", None).await?;
        seed_medium(&mut transaction, 70, 7, 0).await?;
        seed_track(&mut transaction, 90, 70, 50, 0).await?;
        // Act
        let (removed, missing) = {
            let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);
            let removed = repository
                .delete_recording(&MusicRecordingFilter {
                    audio_id: Some(30),
                    ..MusicRecordingFilter::default()
                })
                .await?;
            let missing = repository
                .delete_recording(&MusicRecordingFilter {
                    audio_id: Some(31),
                    ..MusicRecordingFilter::default()
                })
                .await?;
            (removed, missing)
        };
        let tracks = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM music_track")
            .fetch_one(&mut *transaction)
            .await?;
        let recordings = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM music_recording")
            .fetch_one(&mut *transaction)
            .await?;

        // Assert
        assert!(removed);
        assert!(!missing);
        assert_eq!(tracks, 0, "the recording's placements are removed");
        assert_eq!(recordings, 0);
        Ok(())
    }

    #[tokio::test]
    async fn music_album_name_is_unique_within_a_group() -> Result<(), Box<dyn Error>> {
        // Arrange: two distinct groups.
        let pool = in_memory_pool().await?;
        sqlx::query(
            "INSERT INTO music_group (music_group_id, stage_name)
             VALUES (1, 'First Group'), (2, 'Second Group')",
        )
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO music_album (music_album_id, name, release_date, music_group_id)
             VALUES (1, 'Same', '1990-04-08', 1)",
        )
        .execute(&pool)
        .await?;

        // Act: the same name is free for another group, but not for the same.
        sqlx::query(
            "INSERT INTO music_album (music_album_id, name, release_date, music_group_id)
             VALUES (2, 'Same', '1990-04-08', 2)",
        )
        .execute(&pool)
        .await?;
        let duplicate = sqlx::query(
            "INSERT INTO music_album (music_album_id, name, release_date, music_group_id)
             VALUES (3, 'Same', '1990-04-08', 1)",
        )
        .execute(&pool)
        .await
        .map_err(RepositoryError::from);

        // Assert
        assert!(
            matches!(duplicate, Err(RepositoryError::AlreadyExist)),
            "a duplicate (name, group) must be refused"
        );
        Ok(())
    }

    #[tokio::test]
    async fn music_album_release_date_is_nullable() -> Result<(), Box<dyn Error>> {
        // Arrange
        let pool = in_memory_pool().await?;

        // Act
        sqlx::query(
            "INSERT INTO music_album (music_album_id, name, release_date, music_group_id)
             VALUES (1, 'Undated', NULL, 0)",
        )
        .execute(&pool)
        .await?;

        // Assert
        let release_date: Option<String> =
            sqlx::query_scalar("SELECT release_date FROM music_album WHERE music_album_id = 1")
                .fetch_one(&pool)
                .await?;
        assert_eq!(release_date, None, "an album may carry no release date");
        Ok(())
    }

    #[tokio::test]
    async fn music_recording_has_no_first_release_date_column() -> Result<(), Box<dyn Error>> {
        // Arrange
        let pool = in_memory_pool().await?;

        // Act
        let columns: Vec<String> =
            sqlx::query_scalar("SELECT name FROM pragma_table_info('music_recording')")
                .fetch_all(&pool)
                .await?;

        // Assert
        assert!(
            !columns.iter().any(|column| column == "first_release_date"),
            "the recording no longer stores a first release date"
        );
        Ok(())
    }

    #[tokio::test]
    async fn unknown_bucket_is_seeded_with_one_digital_medium() -> Result<(), Box<dyn Error>> {
        // Arrange
        let pool = in_memory_pool().await?;

        // Act: read the seeded bucket.
        let album: (String, Option<String>, i64) = sqlx::query_as(
            "SELECT name, release_date, music_group_id
             FROM music_album WHERE music_album_id = 0",
        )
        .fetch_one(&pool)
        .await?;
        let group: String =
            sqlx::query_scalar("SELECT stage_name FROM music_group WHERE music_group_id = 0")
                .fetch_one(&pool)
                .await?;
        let genres: Vec<String> =
            sqlx::query_scalar("SELECT genre_id FROM music_album_genre WHERE music_album_id = 0")
                .fetch_all(&pool)
                .await?;
        let mediums: Vec<(String, i64)> =
            sqlx::query_as("SELECT type, medium_index FROM music_medium WHERE music_album_id = 0")
                .fetch_all(&pool)
                .await?;
        let tracks: i64 =
            sqlx::query_scalar("SELECT count(*) FROM music_track WHERE music_medium_id = 0")
                .fetch_one(&pool)
                .await?;

        // Assert
        assert_eq!(album.0, "Unknown");
        assert_eq!(album.1, None, "the bucket carries no release date");
        assert_eq!(album.2, 0, "the bucket belongs to group 0");
        assert_eq!(group, "Unknown");
        assert_eq!(genres, ["UNKNOWN"]);
        assert_eq!(mediums, [("DIGITAL".to_owned(), 1)]);
        assert_eq!(tracks, 0, "the bucket medium starts empty");
        Ok(())
    }

    #[tokio::test]
    async fn unknown_bucket_cannot_be_deleted_or_modified() -> Result<(), Box<dyn Error>> {
        // Arrange
        let pool = in_memory_pool().await?;

        // Act & Assert: each guard refuses a delete and an update.
        let group_delete = sqlx::query("DELETE FROM music_group WHERE music_group_id = 0")
            .execute(&pool)
            .await
            .map_err(RepositoryError::from);
        let group_update =
            sqlx::query("UPDATE music_group SET stage_name = 'Other' WHERE music_group_id = 0")
                .execute(&pool)
                .await
                .map_err(RepositoryError::from);
        let album_delete = sqlx::query("DELETE FROM music_album WHERE music_album_id = 0")
            .execute(&pool)
            .await
            .map_err(RepositoryError::from);
        let album_update =
            sqlx::query("UPDATE music_album SET name = 'Other' WHERE music_album_id = 0")
                .execute(&pool)
                .await
                .map_err(RepositoryError::from);
        let medium_delete = sqlx::query("DELETE FROM music_medium WHERE music_medium_id = 0")
            .execute(&pool)
            .await
            .map_err(RepositoryError::from);
        let medium_update =
            sqlx::query("UPDATE music_medium SET type = 'CD' WHERE music_medium_id = 0")
                .execute(&pool)
                .await
                .map_err(RepositoryError::from);

        assert!(matches!(group_delete, Err(RepositoryError::Conflict)));
        assert!(matches!(group_update, Err(RepositoryError::Conflict)));
        assert!(matches!(album_delete, Err(RepositoryError::Conflict)));
        assert!(matches!(album_update, Err(RepositoryError::Conflict)));
        assert!(matches!(medium_delete, Err(RepositoryError::Conflict)));
        assert!(matches!(medium_update, Err(RepositoryError::Conflict)));
        Ok(())
    }

    #[tokio::test]
    async fn genre_insert_normalises_genre_id_uppercase() -> Result<(), Box<dyn Error>> {
        // Arrange
        let pool = in_memory_pool().await?;

        // Act
        sqlx::query("INSERT INTO genre (genre_id) VALUES ('rock')")
            .execute(&pool)
            .await?;

        // Assert
        let stored: String =
            sqlx::query_scalar("SELECT genre_id FROM genre WHERE genre_id = 'ROCK'")
                .fetch_one(&pool)
                .await?;
        assert_eq!(
            stored, "ROCK",
            "the insert trigger must normalise genre_id to uppercase"
        );
        Ok(())
    }

    #[tokio::test]
    async fn genre_update_normalises_genre_id_uppercase() -> Result<(), Box<dyn Error>> {
        // Arrange
        let pool = in_memory_pool().await?;
        sqlx::query("INSERT INTO genre (genre_id) VALUES ('JAZZ')")
            .execute(&pool)
            .await?;

        // Act
        sqlx::query("UPDATE genre SET genre_id = 'jazz' WHERE genre_id = 'JAZZ'")
            .execute(&pool)
            .await?;

        // Assert
        let stored: String =
            sqlx::query_scalar("SELECT genre_id FROM genre WHERE genre_id = 'JAZZ'")
                .fetch_one(&pool)
                .await?;
        assert_eq!(
            stored, "JAZZ",
            "the update trigger must normalise genre_id to uppercase"
        );
        Ok(())
    }

    #[tokio::test]
    async fn genre_update_normalises_referenced_genre_id() -> Result<(), Box<dyn Error>> {
        // Arrange: a genre referenced by a music album.
        let pool = in_memory_pool().await?;
        sqlx::query(
            "INSERT INTO music_album (music_album_id, name, release_date, music_group_id)
             VALUES (1, 'Album', '2026-01-01', 0)",
        )
        .execute(&pool)
        .await?;
        sqlx::query("INSERT INTO genre (genre_id) VALUES ('ROCK')")
            .execute(&pool)
            .await?;
        sqlx::query("INSERT INTO music_album_genre (music_album_id, genre_id) VALUES (1, 'ROCK')")
            .execute(&pool)
            .await?;

        // Act
        sqlx::query("UPDATE genre SET genre_id = 'rock' WHERE genre_id = 'ROCK'")
            .execute(&pool)
            .await
            .map_err(RepositoryError::from)?;

        // Assert: the parent keeps its normalised key and the child still resolves.
        let stored: String =
            sqlx::query_scalar("SELECT genre_id FROM genre WHERE genre_id = 'ROCK'")
                .fetch_one(&pool)
                .await?;
        assert_eq!(
            stored, "ROCK",
            "the update must keep the genre key uppercase"
        );
        let children: i64 =
            sqlx::query_scalar("SELECT count(*) FROM music_album_genre WHERE genre_id = 'ROCK'")
                .fetch_one(&pool)
                .await?;
        assert_eq!(
            children, 1,
            "the child row must still resolve to its parent"
        );
        Ok(())
    }

    #[tokio::test]
    async fn genre_update_colliding_with_existing_key_is_rejected() -> Result<(), Box<dyn Error>> {
        // Arrange
        let pool = in_memory_pool().await?;
        sqlx::query("INSERT INTO genre (genre_id) VALUES ('ROCK')")
            .execute(&pool)
            .await?;
        sqlx::query("INSERT INTO genre (genre_id) VALUES ('POP')")
            .execute(&pool)
            .await?;

        // Act: the normalising update collides with the existing uppercase row.
        let result = sqlx::query("UPDATE genre SET genre_id = 'rock' WHERE genre_id = 'POP'")
            .execute(&pool)
            .await
            .map_err(RepositoryError::from);

        // Assert
        assert!(matches!(result, Err(RepositoryError::AlreadyExist)));
        Ok(())
    }

    #[tokio::test]
    async fn a_library_cover_backs_one_album() -> Result<(), Box<dyn Error>> {
        // Arrange
        let pool = in_memory_pool().await?;
        seed_media(&pool).await?;
        sqlx::query(
            "INSERT INTO music_album (music_album_id, name, release_date, cover_image_id, music_group_id)
             VALUES (1, 'First', '1990-04-08', 1, 0)",
        )
        .execute(&pool)
        .await?;

        // Act: a second album names the same image.
        let second = sqlx::query(
            "INSERT INTO music_album (music_album_id, name, release_date, cover_image_id, music_group_id)
             VALUES (2, 'Second', '1990-04-08', 1, 0)",
        )
        .execute(&pool)
        .await
        .map_err(RepositoryError::from);

        // Assert: the first album keeps the image and the second refuses.
        let kept: Option<i64> =
            sqlx::query_scalar("SELECT cover_image_id FROM music_album WHERE music_album_id = 1")
                .fetch_one(&pool)
                .await?;
        assert_eq!(kept, Some(1));
        assert!(matches!(second, Err(RepositoryError::Conflict)));
        Ok(())
    }

    #[tokio::test]
    async fn medium_id_is_the_album_scoped_identity() -> Result<(), Box<dyn Error>> {
        // Arrange
        let mut transaction = begin_transaction().await?;
        seed_album(&mut transaction, 1, "Kind of Blue", Some("STUDIO")).await?;
        seed_album(&mut transaction, 2, "Sketches", None).await?;
        seed_medium(&mut transaction, 40, 1, 1).await?;
        seed_medium(&mut transaction, 41, 1, 2).await?;
        seed_medium(&mut transaction, 42, 2, 1).await?;

        // Act
        let mut repository = SqlxMusicAlbumRepository::new(&mut transaction);
        let first = repository.medium_id(1, 1).await?;
        let second = repository.medium_id(1, 2).await?;
        let other_album = repository.medium_id(2, 1).await?;
        let missing = repository.medium_id(1, 3).await?;

        // Assert
        assert_eq!(first, Some(40));
        assert_eq!(second, Some(41));
        assert_eq!(other_album, Some(42));
        assert_eq!(missing, None);
        Ok(())
    }

    // proves: SCN-METADATA-ENRICHMENT-024-F — Recovery
    #[tokio::test]
    async fn a_failed_apply_write_stores_no_part_of_the_entry() -> Result<(), Box<dyn Error>> {
        // Arrange: the write renames the album first, then places a recording that is absent.
        use crate::domain::port::{
            LibraryUnitOfWork as _, UnitOfWork as _, UnitOfWorkFactory as _,
        };
        use crate::infrastructure::outbound::sqlx::SqlxUnitOfWorkFactory;

        let pool = in_memory_pool().await?;
        sqlx::query(
            "INSERT INTO music_album (music_album_id, name, release_date, music_group_id)
             VALUES (1, 'Kind of Blue', '1959-08-17', 0)",
        )
        .execute(&pool)
        .await?;
        let factory = SqlxUnitOfWorkFactory::new(pool.clone());
        let mut write = factory.begin_write().await?;
        let stored = write
            .music_albums()
            .search(&MusicAlbumFilter {
                id: Some(1),
                ..MusicAlbumFilter::default()
            })
            .await?
            .into_iter()
            .next()
            .ok_or("the seeded album must exist")?;
        let renamed = MusicAlbum::try_new(
            1,
            "A new name".to_owned(),
            stored.release_date(),
            stored.production_type(),
            stored.genre_ids().to_vec(),
            stored.music_group_id(),
            stored.music_group_ids().map(<[_]>::to_vec),
            stored.cover_image_id(),
            vec![MusicMedium::new(
                MediumIndex::Digital(1),
                vec![MusicRecording::try_new(
                    999,
                    Some("So What".to_owned()),
                    None,
                    20,
                    10,
                    None,
                    TrackIndex::MediumIndex(0),
                )?],
            )],
        )?;

        // Act: a later statement of the write fails, and the apply discards the unit of work.
        let failure = write.music_albums().save(renamed).await;
        write.rollback().await?;

        // Assert: no field of the entry changed.
        assert!(
            matches!(failure, Err(RepositoryError::DataIntegrityViolation)),
            "the unknown recording must fail the later write"
        );
        let mut read = factory.begin().await?;
        let unchanged = read
            .music_albums()
            .search(&MusicAlbumFilter {
                id: Some(1),
                ..MusicAlbumFilter::default()
            })
            .await?
            .into_iter()
            .next()
            .ok_or("the album must still exist")?;
        assert_eq!(
            unchanged.name(),
            "Kind of Blue",
            "the name changed by the failed write must be rolled back"
        );
        assert_eq!(unchanged.release_date(), stored.release_date());
        assert_eq!(unchanged.production_type(), stored.production_type());
        assert_eq!(unchanged.genre_ids(), stored.genre_ids());
        assert_eq!(unchanged.cover_image_id(), stored.cover_image_id());
        assert_eq!(unchanged.music_group_id(), stored.music_group_id());
        assert!(
            unchanged.mediums().is_empty(),
            "the medium the failed write placed must not be stored"
        );
        Ok(())
    }
}

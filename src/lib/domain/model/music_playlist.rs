//! The `MusicPlaylist` model.

use std::collections::HashMap;

use chrono::NaiveDateTime;

use crate::domain::NumericID;
use crate::domain::model::{MusicRecording, TrackIndex};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum MusicPlaylistError {
    #[error("the requested order is not a valid permutation of the playlist tracks")]
    InvalidOrder,
    #[error("the recording is already present in the playlist")]
    RecordingAlreadyPresent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MusicPlaylist {
    cover_image_id: Option<NumericID>,
    created_at: NaiveDateTime,
    id: NumericID,
    is_public: bool,
    last_modified_at: NaiveDateTime,
    name: String,
    tracks: Vec<MusicRecording>,
    user_id: NumericID,
}

impl MusicPlaylist {
    pub(crate) fn add_track(
        &mut self,
        recording: MusicRecording,
    ) -> Result<(), MusicPlaylistError> {
        self.ensure_recording_absent(recording.id())?;
        self.tracks.push(recording);
        Ok(())
    }

    pub(crate) fn apply_order(
        &mut self,
        order: &[(u32, NumericID)],
    ) -> Result<(), MusicPlaylistError> {
        let mut by_id: HashMap<NumericID, MusicRecording> = self
            .tracks
            .drain(..)
            .map(|track| (track.id(), track))
            .collect();
        let mut reordered = Vec::with_capacity(order.len());
        for &(new_index, recording_id) in order {
            let track = by_id
                .remove(&recording_id)
                .ok_or(MusicPlaylistError::InvalidOrder)?;
            reordered.push(
                MusicRecording::try_new(
                    track.id(),
                    track.name().map(str::to_owned),
                    track.isrc_code().map(str::to_owned),
                    track.audio_id(),
                    track.file_id(),
                    track.music_group_ids().map(<[_]>::to_vec),
                    TrackIndex::PlaylistIndex(new_index),
                )
                .map_err(|_| MusicPlaylistError::InvalidOrder)?,
            );
        }
        self.tracks = reordered;
        Ok(())
    }

    #[must_use]
    pub(crate) fn cover_image_id(&self) -> Option<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn created_at(&self) -> NaiveDateTime {
        self.created_at
    }

    pub(crate) fn ensure_recording_absent(
        &self,
        recording_id: NumericID,
    ) -> Result<(), MusicPlaylistError> {
        if self.tracks.iter().any(|track| track.id() == recording_id) {
            return Err(MusicPlaylistError::RecordingAlreadyPresent);
        }
        Ok(())
    }

    #[must_use]
    pub(crate) fn id(&self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn is_public(&self) -> bool {
        self.is_public
    }

    #[must_use]
    pub(crate) fn last_modified_at(&self) -> NaiveDateTime {
        self.last_modified_at
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(
        id: NumericID,
        name: String,
        created_at: NaiveDateTime,
        last_modified_at: NaiveDateTime,
        user_id: NumericID,
        is_public: bool,
        cover_image_id: Option<NumericID>,
        tracks: Vec<MusicRecording>,
    ) -> Self {
        Self {
            cover_image_id,
            created_at,
            id,
            is_public,
            last_modified_at,
            name,
            tracks,
            user_id,
        }
    }

    pub(crate) fn remove_track(&mut self, track_index: u32) -> bool {
        let before = self.tracks.len();
        self.tracks
            .retain(|track| track.index().playlist_index() != Some(track_index));
        self.tracks.len() != before
    }

    pub(crate) fn set_cover_image_id(&mut self, cover_image_id: Option<NumericID>) {
        self.cover_image_id = cover_image_id;
    }

    pub(crate) fn set_is_public(&mut self, is_public: bool) {
        self.is_public = is_public;
    }

    pub(crate) fn set_name(&mut self, name: String) {
        self.name = name;
    }

    pub(crate) fn touch(&mut self, last_modified_at: NaiveDateTime) {
        self.last_modified_at = last_modified_at;
    }

    #[must_use]
    pub(crate) fn tracks(&self) -> &[MusicRecording] {
        &self.tracks
    }

    #[must_use]
    pub(crate) fn user_id(&self) -> NumericID {
        self.user_id
    }

    pub(crate) fn validate_order(
        &self,
        order: &[u32],
    ) -> Result<Vec<(u32, NumericID)>, MusicPlaylistError> {
        let current: HashMap<u32, NumericID> = self
            .tracks
            .iter()
            .map(|track| {
                track
                    .index()
                    .playlist_index()
                    .map(|index| (index, track.id()))
                    .ok_or(MusicPlaylistError::InvalidOrder)
            })
            .collect::<Result<_, _>>()?;
        if order.len() != current.len() {
            return Err(MusicPlaylistError::InvalidOrder);
        }

        let mut seen = Vec::with_capacity(order.len());
        let mut reordered = Vec::with_capacity(order.len());
        for (new_index, old_index) in order.iter().enumerate() {
            if seen.contains(old_index) {
                return Err(MusicPlaylistError::InvalidOrder);
            }
            let recording_id = current
                .get(old_index)
                .copied()
                .ok_or(MusicPlaylistError::InvalidOrder)?;
            seen.push(*old_index);
            reordered.push((
                u32::try_from(new_index).map_err(|_| MusicPlaylistError::InvalidOrder)?,
                recording_id,
            ));
        }
        Ok(reordered)
    }
}

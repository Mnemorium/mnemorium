//! The playlist invariant: a playlist holds only what its owner may read.
//!
//! A permission, role or placement change that removes the owner's
//! `ViewMetadata` on a stored recording removes the occurrence in the same
//! transaction. There is no background reconciler: the caller of this module
//! is the mutation that broke the invariant.

use chrono::Utc;

use crate::application::authorization::authorize;
use crate::domain::NumericID;
use crate::domain::model::{
    Action, MusicPlaylist, MusicRecording, ResourceKind, ResourceRef, User,
};
use crate::domain::port::{
    IdentityUnitOfWork, LibraryUnitOfWork, MusicPlaylistFilter, MusicPlaylistRepository as _,
    RepositoryError, UserFilter, UserRepository as _, UserUnitOfWork,
};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum OwnerScope {
    All,
    User(NumericID),
    Users(Vec<NumericID>),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum PruneError {
    #[error("the playlist invariant could not be repaired: {0}")]
    Unknown(#[source] anyhow::Error),
}

impl From<RepositoryError> for PruneError {
    fn from(error: RepositoryError) -> Self {
        Self::Unknown(error.into())
    }
}

pub(crate) async fn prune_playlists_for<U>(
    unit_of_work: &mut U,
    scope: OwnerScope,
) -> Result<(), PruneError>
where
    U: IdentityUnitOfWork + LibraryUnitOfWork + UserUnitOfWork,
{
    let owner_ids = match scope {
        OwnerScope::User(id) => vec![id],
        OwnerScope::Users(ids) => ids,
        OwnerScope::All => {
            let mut owners = unit_of_work
                .music_playlists()
                .search(&MusicPlaylistFilter::default())
                .await?
                .into_iter()
                .map(|playlist| playlist.user_id())
                .collect::<Vec<_>>();
            owners.sort_unstable();
            owners.dedup();
            owners
        }
    };

    let mut seen = Vec::with_capacity(owner_ids.len());
    for owner_id in owner_ids {
        if seen.contains(&owner_id) {
            continue;
        }
        seen.push(owner_id);
        let Some(owner) = unit_of_work
            .users()
            .search(&UserFilter {
                id: Some(owner_id),
                ..UserFilter::default()
            })
            .await?
            .into_iter()
            .next()
        else {
            continue;
        };
        let playlists = unit_of_work
            .music_playlists()
            .search(&MusicPlaylistFilter {
                user_id: Some(owner_id),
                ..MusicPlaylistFilter::default()
            })
            .await?;
        for playlist in playlists {
            if let Some(changed) = prune_playlist(unit_of_work, &owner, playlist).await? {
                unit_of_work
                    .music_playlists()
                    .save(changed)
                    .await
                    .map_err(|error| PruneError::Unknown(error.into()))?;
            }
        }
    }
    Ok(())
}

pub(crate) async fn readable_view<U>(
    unit_of_work: &mut U,
    caller: &User,
    mut playlist: MusicPlaylist,
) -> Result<MusicPlaylist, PruneError>
where
    U: IdentityUnitOfWork,
{
    let total = playlist.tracks().len();
    let mut keep = Vec::with_capacity(total);
    for track in playlist.tracks() {
        if readable(unit_of_work, caller, track).await {
            let next =
                u32::try_from(keep.len()).map_err(|error| PruneError::Unknown(error.into()))?;
            keep.push((next, track.id()));
        }
    }
    if keep.len() != total {
        playlist
            .apply_order(&keep)
            .map_err(|error| PruneError::Unknown(error.into()))?;
    }
    Ok(playlist)
}

async fn prune_playlist<U>(
    unit_of_work: &mut U,
    owner: &User,
    mut playlist: MusicPlaylist,
) -> Result<Option<MusicPlaylist>, PruneError>
where
    U: IdentityUnitOfWork + LibraryUnitOfWork,
{
    let total = playlist.tracks().len();
    let mut keep = Vec::with_capacity(total);
    for track in playlist.tracks() {
        if track.index().playlist_index().is_none() {
            continue;
        }
        if readable(unit_of_work, owner, track).await {
            let next =
                u32::try_from(keep.len()).map_err(|error| PruneError::Unknown(error.into()))?;
            keep.push((next, track.id()));
        }
    }
    if keep.len() == total {
        return Ok(None);
    }
    playlist
        .apply_order(&keep)
        .map_err(|error| PruneError::Unknown(error.into()))?;
    playlist.touch(Utc::now().naive_utc());
    Ok(Some(playlist))
}

async fn readable<U>(unit_of_work: &mut U, owner: &User, track: &MusicRecording) -> bool
where
    U: IdentityUnitOfWork,
{
    authorize(
        &mut unit_of_work.resources(),
        owner,
        ResourceRef::new(ResourceKind::MusicRecording, track.id()),
        Action::ViewMetadata,
        None,
    )
    .await
    .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::domain::model::{
        Grant, GrantEffect, MusicPlaylist, MusicRecording, Principal, RelationSource, Resource,
        ResourceAccess, ResourceKind, ResourceRelationKind, ResourceRole, Role, TrackIndex, User,
        Visibility,
    };
    use crate::domain::port::{
        MockMusicPlaylistRepository, MockResourceRepository, MockUserRepository,
    };
    use crate::test_helpers::TestUnitOfWork;
    use chrono::NaiveDateTime;
    use std::error::Error;
    use std::sync::{Arc, Mutex};

    fn user(id: i64) -> Result<User, Box<dyn Error>> {
        Ok(User::try_new(
            id,
            "owner".to_owned(),
            None,
            id,
            Role::Standard,
        )?)
    }

    fn track(recording_id: i64, index: u32) -> Result<MusicRecording, Box<dyn Error>> {
        Ok(MusicRecording::try_new(
            recording_id,
            Some(format!("track {recording_id}")),
            None,
            recording_id,
            recording_id,
            None,
            TrackIndex::PlaylistIndex(index),
        )?)
    }

    fn playlist(user_id: i64, tracks: Vec<MusicRecording>) -> MusicPlaylist {
        MusicPlaylist::new(
            10,
            "Mix".to_owned(),
            NaiveDateTime::default(),
            NaiveDateTime::default(),
            user_id,
            false,
            None,
            tracks,
        )
    }

    fn recording_resource(id: i64, allow: bool) -> ResourceAccess {
        let resource = Resource::from_stored(
            id,
            ResourceKind::MusicRecording,
            id,
            None,
            None,
            Visibility::Private,
        );
        let grants = if allow {
            vec![Grant::from_stored(
                1,
                Principal::User(1),
                id,
                ResourceRole::Viewer,
                crate::domain::model::ChildKind::All,
                GrantEffect::Allow,
            )]
        } else {
            vec![Grant::from_stored(
                1,
                Principal::User(1),
                id,
                ResourceRole::Viewer,
                crate::domain::model::ChildKind::All,
                GrantEffect::Deny,
            )]
        };
        ResourceAccess::new(resource, Vec::new(), grants, Vec::new())
    }

    #[tokio::test]
    async fn a_removed_occurrence_compacts_and_advances_the_time() -> Result<(), Box<dyn Error>> {
        // Arrange: the second recording is denied.
        let owner = user(1)?;
        let owner_id = owner.id();
        let mut users = MockUserRepository::new();
        users.expect_search().returning(move |filter| {
            let found = filter
                .id
                .filter(|candidate| *candidate == owner_id)
                .map(|_| owner.clone());
            Box::pin(async move { Ok(found.into_iter().collect()) })
        });
        let stored = playlist(1, vec![track(30, 0)?, track(31, 1)?, track(32, 2)?]);
        let stored_owner = stored.user_id();
        let stored_id = stored.id();
        let saved = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&saved);
        let mut playlists = MockMusicPlaylistRepository::new();
        playlists.expect_search().returning(move |filter| {
            let found = if filter.user_id == Some(stored_owner) || filter.id == Some(stored_id) {
                vec![stored.clone()]
            } else {
                Vec::new()
            };
            Box::pin(async move { Ok(found) })
        });
        playlists.expect_save().returning(move |saved_playlist| {
            recorded
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(saved_playlist.clone());
            Box::pin(async move { Ok(saved_playlist) })
        });
        let mut unit_of_work = TestUnitOfWork {
            music_playlists: playlists,
            users,
            ..TestUnitOfWork::default()
        };
        let mut resources = MockResourceRepository::new();
        resources.expect_search().returning(|filter, _| {
            let id = filter.entity_id.unwrap_or_default();
            let access = recording_resource(id, id != 31);
            Box::pin(async move { Ok(vec![access]) })
        });
        unit_of_work.resources = resources;

        // Act
        prune_playlists_for(&mut unit_of_work, OwnerScope::User(1)).await?;

        // Assert
        let saved = saved
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        assert_eq!(saved.len(), 1);
        let saved = saved
            .first()
            .ok_or_else(|| std::io::Error::other("the playlist must be saved"))?;
        assert_eq!(saved.tracks().len(), 2);
        assert_eq!(saved.tracks().first().map(MusicRecording::id), Some(30));
        assert_eq!(saved.tracks().get(1).map(MusicRecording::id), Some(32));
        assert_eq!(
            saved
                .tracks()
                .get(1)
                .and_then(|track| track.index().playlist_index()),
            Some(1)
        );
        assert!(saved.last_modified_at() > NaiveDateTime::default());
        Ok(())
    }

    #[tokio::test]
    async fn a_containment_holder_keeps_the_occurrence() -> Result<(), Box<dyn Error>> {
        // Arrange: the recording stays readable through an album membership.
        let owner = user(1)?;
        let owner_id = owner.id();
        let mut users = MockUserRepository::new();
        users.expect_search().returning(move |filter| {
            let found = filter
                .id
                .filter(|candidate| *candidate == owner_id)
                .map(|_| owner.clone());
            Box::pin(async move { Ok(found.into_iter().collect()) })
        });
        let stored = playlist(1, vec![track(30, 0)?]);
        let stored_owner = stored.user_id();
        let stored_id = stored.id();
        let saved = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&saved);
        let mut playlists = MockMusicPlaylistRepository::new();
        playlists.expect_search().returning(move |filter| {
            let found = if filter.user_id == Some(stored_owner) || filter.id == Some(stored_id) {
                vec![stored.clone()]
            } else {
                Vec::new()
            };
            Box::pin(async move { Ok(found) })
        });
        playlists.expect_save().returning(move |saved_playlist| {
            recorded
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(saved_playlist.clone());
            Box::pin(async move { Ok(saved_playlist) })
        });
        let mut unit_of_work = TestUnitOfWork {
            music_playlists: playlists,
            users,
            ..TestUnitOfWork::default()
        };
        let mut resources = MockResourceRepository::new();
        resources.expect_search().returning(|_, _| {
            let album = Resource::from_stored(
                9,
                ResourceKind::MusicAlbum,
                9,
                None,
                None,
                Visibility::Public,
            );
            let recording = Resource::from_stored(
                30,
                ResourceKind::MusicRecording,
                30,
                None,
                None,
                Visibility::Private,
            );
            let access = ResourceAccess::new(
                recording,
                Vec::new(),
                Vec::new(),
                vec![RelationSource::new(
                    ResourceRelationKind::AlbumMember,
                    album,
                    Vec::new(),
                    Vec::new(),
                )],
            );
            Box::pin(async move { Ok(vec![access]) })
        });
        unit_of_work.resources = resources;

        // Act
        prune_playlists_for(&mut unit_of_work, OwnerScope::User(1)).await?;

        // Assert: nothing is saved because the track stays readable.
        assert!(
            saved
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .is_empty()
        );
        Ok(())
    }
}

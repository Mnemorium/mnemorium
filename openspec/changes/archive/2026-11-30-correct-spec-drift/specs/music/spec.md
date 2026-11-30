# Spec Delta

## MODIFIED Requirements

### Requirement: REQ-MUSIC-033 — A playlist stores only recordings its owner may read

A playlist SHALL hold a recording only while the playlist's owner may `ViewMetadata` it. A change to a grant, a deny, a
visibility, a user's role or a recording's placement that removes that access SHALL remove every affected occurrence in
the same transaction, advance the playlist's **Last-modified time**, and re-index the remaining tracks from zero. No
background pass SHALL repair a playlist.

A role grant stops at a private resource (`REQ-AUTHORIZATION-035`), so a private album removes the catalogue role's
access to its recordings. A change between the seeded `Admin` and `Standard` roles does not remove access, because both
roles reach a public catalogue recording and neither crosses a private one.

#### Scenario: SCN-MUSIC-033-A — A revoked share removes the track

- **WHEN** the owner's access to a stored recording is revoked
- **THEN** the occurrence is removed, the last-modified time advances and the remaining indices are contiguous

#### Scenario: SCN-MUSIC-033-B — A deny removes the track

- **WHEN** a deny on the recording or its holder removes the owner's access
- **THEN** the occurrence is removed in the same transaction

#### Scenario: SCN-MUSIC-033-C — A visibility change removes the track

- **WHEN** a visibility change removes the owner's access to the holder
- **THEN** every affected occurrence of that owner's playlists is removed

#### Scenario: SCN-MUSIC-033-D — A role change removes the track

- **WHEN** a user's role changes between `Admin` and `Standard`
- **THEN** the occurrence stays, because both roles reach a public catalogue recording

#### Scenario: SCN-MUSIC-033-E — A move removes the track

- **WHEN** a recording is moved to a holder the playlist's owner may not read
- **THEN** the occurrence is removed from every affected playlist

#### Scenario: SCN-MUSIC-033-F — A failed prune rolls back the access change

- **WHEN** the removal fails after the access change is applied
- **THEN** neither the access change nor the removal is stored

#### Scenario: SCN-MUSIC-033-G — A second holder keeps the track

- **WHEN** the recording remains readable through an `AlbumMember` holder
- **THEN** the occurrence is kept

#### Scenario: SCN-MUSIC-033-H — Another owner is untouched

- **WHEN** one owner loses access
- **THEN** another owner's playlists are unchanged

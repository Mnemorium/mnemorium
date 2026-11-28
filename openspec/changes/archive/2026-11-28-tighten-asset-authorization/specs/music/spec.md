# Spec Delta

## MODIFIED Requirements

### Requirement: REQ-MUSIC-021 — Read one playlist

The system SHALL return one playlist the caller may `View`, carrying its identifier, owner, name, **Visibility**, cover,
timestamps, the number of tracks the caller may read, and those readable tracks in ascending index order. A playlist's
track collection SHALL carry the same representation as the playlist. A playlist the caller may not view SHALL answer
`404 Not Found`.

#### Scenario: SCN-MUSIC-021-A — An existing playlist

- **WHEN** the caller requests a playlist it may view
- **THEN** the system answers `200 OK` with its metadata and the readable tracks in ascending index order

#### Scenario: SCN-MUSIC-021-B — The track collection

- **WHEN** the caller requests the collection of a playlist's tracks
- **THEN** the system answers the same representation as the playlist read

#### Scenario: SCN-MUSIC-021-C — Unknown, invisible or invalid

- **WHEN** the playlist is unknown or the caller may not view it
- **THEN** the system answers `404 Not Found`
- **AND** when the identifier is not valid, the system answers `400 Bad Request`

#### Scenario: SCN-MUSIC-021-D — An unreadable track is omitted

- **WHEN** a public playlist holds a recording the caller may not read
- **THEN** the track is absent from the representation and from the reported track count

### Requirement: REQ-MUSIC-022 — Read one playlist track

The system SHALL return one track addressed by its index in the playlist, when the caller may `ViewMetadata` the
recording. An index the playlist does not sequence, a track the caller may not read, or a playlist the caller may not
view SHALL answer `404 Not Found`.

#### Scenario: SCN-MUSIC-022-A — An existing track

- **WHEN** the caller requests an index the playlist sequences and may read
- **THEN** the system answers `200 OK` with the track representation

#### Scenario: SCN-MUSIC-022-B — Position not sequenced

- **WHEN** the requested index is not held by the playlist
- **THEN** the system answers `404 Not Found`

#### Scenario: SCN-MUSIC-022-C — The track is unreadable

- **WHEN** the playlist sequences the index but the caller may not read the recording
- **THEN** the system answers `404 Not Found`

### Requirement: REQ-MUSIC-023 — Index a playlist's tracks from zero

A playlist's returned tracks SHALL be the caller's readable subset, indexed from zero and returned in ascending index
order. A track representation SHALL carry its index as `id`, the shared recording as `recording_id`, the backing file as
`file_id`, the recording's name and ISRC, and a playlist link. A playlist track SHALL carry no artwork of its own
(`REQ-COVER-ART-006`).

#### Scenario: SCN-MUSIC-023-A — Contiguous indices

- **WHEN** a playlist holds tracks
- **THEN** their returned indices are `0` to `n-1` with no gap

#### Scenario: SCN-MUSIC-023-B — The track representation

- **WHEN** the system returns a playlist track
- **THEN** it carries its index, `recording_id`, `file_id`, the recording's name and ISRC, and the playlist link

#### Scenario: SCN-MUSIC-023-C — A removal compacts the stored list

- **WHEN** a stored occurrence is removed from a playlist
- **THEN** the remaining stored occurrences are re-indexed from zero

## ADDED Requirements

### Requirement: REQ-MUSIC-033 — A playlist stores only recordings its owner may read

A playlist SHALL hold a recording only while the playlist's owner may `ViewMetadata` it. A change to a grant, a deny, a
visibility, a user's role or a recording's placement that removes that access SHALL remove every affected occurrence in
the same transaction, advance the playlist's **Last-modified time**, and re-index the remaining tracks from zero. No
background pass SHALL repair a playlist.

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

- **WHEN** a user's role changes so that a stored recording is no longer readable
- **THEN** the occurrence is removed from that user's playlists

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

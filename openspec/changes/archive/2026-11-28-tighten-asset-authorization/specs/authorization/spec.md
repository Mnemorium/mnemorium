# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: REQ-AUTHORIZATION-025 — Assets are resources with an authorization parent`
- TO: `### Requirement: REQ-AUTHORIZATION-025 — An asset is readable only through its holder`

## REMOVED Requirements

### Requirement: REQ-AUTHORIZATION-003 — Containment and reference edges lend read access only

**Reason**: The relation model now separates containment from reference and credit edges; the old rule let a playlist or
a group make unrelated content readable.

**Migration**: Use `AlbumMember` for containment. Attach no read authority to `PlaylistEntry` or `GroupMember`. A caller
that relied on a playlist or a group to read content must be granted on the content's holder instead.

## MODIFIED Requirements

### Requirement: REQ-AUTHORIZATION-025 — An asset is readable only through its holder

A file, image, audio or video SHALL be a resource whose authorization parent is its holder: its typed asset, the gallery
item, the playlist, the film, the show, the season, the album, the music group or the recording. A caller SHALL read the
asset only when the caller is the root, owns the asset, or its holder allows the action. A grant naming the asset SHALL
NOT make it readable. An asset with no holder SHALL be readable only by its owner and the root.

#### Scenario: SCN-AUTHORIZATION-025-A — Catalogue artwork follows its resource

- **WHEN** a caller holds `View` on an album, a film, a show or a season
- **THEN** the artwork it covers is readable and its backing file is readable

#### Scenario: SCN-AUTHORIZATION-025-B — A gallery image follows its gallery

- **WHEN** a caller holds `View` on a gallery
- **THEN** an image of one of its items is readable

#### Scenario: SCN-AUTHORIZATION-025-C — An orphan asset is owner-only

- **WHEN** a caller neither owns the asset nor is the root and the asset has no holder
- **THEN** the system answers `404 Not Found`

#### Scenario: SCN-AUTHORIZATION-025-D — A playlist cover follows its playlist

- **WHEN** a caller holds `View` on a playlist
- **THEN** its cover image is readable

#### Scenario: SCN-AUTHORIZATION-025-E — A deny on the holder denies the asset

- **WHEN** the holder denies the caller the action
- **THEN** the asset's read is denied and the system answers `404 Not Found`

#### Scenario: SCN-AUTHORIZATION-025-F — A grant on the asset grants nothing

- **WHEN** a grant names the asset but its holder does not allow the action
- **THEN** the asset is not readable

### Requirement: REQ-AUTHORIZATION-034 — Grants are validated

A grant SHALL name a known principal, a known resource, a resource role from the grantable set (`Viewer`, `Downloader`,
`Contributor`, `Editor`, `Manager`), a child kind and an effect. A `CreateChild` grant SHALL name its `ChildKind`, and
`ChildKind::Admin` SHALL NOT be grantable. A grant SHALL NOT name an asset kind (`IMAGE`, `VIDEO`, `AUDIO` or `FILE`). A
duplicate, an unknown principal or resource, a role outside the set, a malformed representation or an asset resource
SHALL answer `422 Unprocessable Content` and store nothing.

#### Scenario: SCN-AUTHORIZATION-034-A — The owner role is refused

- **WHEN** a grant names `Owner`
- **THEN** the system answers `422 Unprocessable Content`

#### Scenario: SCN-AUTHORIZATION-034-B — Permission administration is refused

- **WHEN** a grant names `ManagePermissions`
- **THEN** the system answers `422 Unprocessable Content`

#### Scenario: SCN-AUTHORIZATION-034-C — A duplicate is refused

- **WHEN** the set names the same principal, resource and role twice
- **THEN** the system answers `422 Unprocessable Content`

#### Scenario: SCN-AUTHORIZATION-034-D — An unknown principal is refused

- **WHEN** a grant names a user or role that does not exist
- **THEN** the system answers `422 Unprocessable Content`

#### Scenario: SCN-AUTHORIZATION-034-E — Admin creation is refused

- **WHEN** a grant names `CreateChild` with `ChildKind::Admin`
- **THEN** the system answers `422 Unprocessable Content`

#### Scenario: SCN-AUTHORIZATION-034-F — An asset resource is refused

- **WHEN** a grant names an image, video, audio or file resource
- **THEN** the system answers `422 Unprocessable Content` and stores nothing

## ADDED Requirements

### Requirement: REQ-AUTHORIZATION-003 — Relations are containment, reference or credit edges

A **resource relation** SHALL be `AlbumMember`, `PlaylistEntry` or `GroupMember`. `AlbumMember` is containment and SHALL
lend `Discover`, `ViewMetadata`, `View` and `Stream` to its target and the target's authorization-parent descendants.
`PlaylistEntry` and `GroupMember` are reference and credit edges and SHALL lend nothing. No relation SHALL lend
`Download`, a write, a share or an admin action, become an authorization parent, or override a `Deny`.

#### Scenario: SCN-AUTHORIZATION-003-A — An album membership lends listening

- **WHEN** a caller may view an album and a recording is an `AlbumMember` of it
- **THEN** the recording and its audio are discoverable, their metadata is readable and the stream allows

#### Scenario: SCN-AUTHORIZATION-003-B — An album membership does not lend download or editing

- **WHEN** a caller may view an album membership's recording
- **THEN** a download or an edit of that recording refuses

#### Scenario: SCN-AUTHORIZATION-003-C — A deny still wins

- **WHEN** the referenced recording carries a `Deny` for the caller
- **THEN** the stream refuses despite the album membership

#### Scenario: SCN-AUTHORIZATION-003-D — A playlist entry lends nothing

- **WHEN** a playlist the caller may view references a recording whose holder the caller may not view
- **THEN** the recording and its audio are not readable or streamable through the playlist

#### Scenario: SCN-AUTHORIZATION-003-E — A group credit lends nothing

- **WHEN** a caller may view a music group and an album is a `GroupMember` of it
- **THEN** the album is not readable through the group

### Requirement: REQ-AUTHORIZATION-041 — A placed asset is owned by its scope owner

An asset SHALL be owned by the owner of its **Asset scope**: the **Root Admin** for `LIBRARY` scope and the owning user
for `USER` scope. An uploaded asset SHALL be an orphan owned by its uploader until it is adopted. Adoption SHALL
transfer ownership to the scope owner once.

#### Scenario: SCN-AUTHORIZATION-041-A — A gallery image is owned by the gallery owner

- **WHEN** an item is added to a gallery
- **THEN** its image or video and the backing file are owned by the gallery's owner

#### Scenario: SCN-AUTHORIZATION-041-B — A catalogue cover is owned by the Root Admin

- **WHEN** an image is attached as a catalogue cover
- **THEN** the image and its backing file are owned by the Root Admin

#### Scenario: SCN-AUTHORIZATION-041-C — An orphan upload is owned by its uploader

- **WHEN** an upload completes and the asset is not adopted
- **THEN** the image, video or audio and the backing file are owned by the uploader

#### Scenario: SCN-AUTHORIZATION-041-D — Adoption transfers ownership once

- **WHEN** an orphan is adopted by a gallery
- **THEN** ownership moves to the gallery's owner and the uploader no longer owns it

### Requirement: REQ-AUTHORIZATION-042 — An asset has one holder

An asset SHALL have at most one holder. Its authorization parent SHALL be set once, from none to a holder, and SHALL NOT
move to another holder. A second attachment SHALL be refused and SHALL store nothing.

#### Scenario: SCN-AUTHORIZATION-042-A — An orphan is adopted once

- **WHEN** an orphan asset is attached to its first holder
- **THEN** the holder becomes its authorization parent

#### Scenario: SCN-AUTHORIZATION-042-B — A second holder is refused

- **WHEN** an asset that already has a holder is attached to another holder
- **THEN** the system answers `409 Conflict` and stores nothing

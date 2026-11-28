# Spec Delta

## MODIFIED Requirements

### Requirement: REQ-COVER-ART-003 — A cover's scope follows the resource it decorates

A **Catalogue** cover SHALL be stored with the `LIBRARY` scope and a playlist cover with the `USER` scope. A scope SHALL
be fixed by the first attachment and SHALL NOT change. Every cover image SHALL have exactly one referrer: a `LIBRARY`
image backs one catalogue resource and a `USER` image backs one gallery item or one playlist cover. A catalogue cover
image and its backing file SHALL be owned by the **Root Admin**; a playlist cover image SHALL be owned by the playlist's
owner. A cover SHALL NOT be gallery media.

#### Scenario: SCN-COVER-ART-003-A — A catalogue cover

- **WHEN** an album, group, film, show or season stores a cover
- **THEN** the image is marked `LIBRARY`

#### Scenario: SCN-COVER-ART-003-B — A playlist cover

- **WHEN** a playlist stores a cover
- **THEN** the image is marked `USER`

#### Scenario: SCN-COVER-ART-003-C — A library image cannot back a playlist

- **WHEN** a playlist cover names an image already marked `LIBRARY`
- **THEN** the write is rejected as a conflict and nothing is stored

#### Scenario: SCN-COVER-ART-003-D — Gallery media is not cover art

- **WHEN** a cover names an image already used as gallery media
- **THEN** the write is rejected as a conflict and nothing is stored

#### Scenario: SCN-COVER-ART-003-E — A user image backs one cover

- **WHEN** a playlist cover names an image that already backs another playlist
- **THEN** the write is rejected as a conflict and nothing is stored

#### Scenario: SCN-COVER-ART-003-F — A library image backs one catalogue cover

- **WHEN** a second catalogue resource names an image that already backs a catalogue cover
- **THEN** the write is rejected as a conflict and nothing is stored

#### Scenario: SCN-COVER-ART-003-G — A catalogue cover is library-owned

- **WHEN** an image is attached as a catalogue cover
- **THEN** the image and its backing file are owned by the Root Admin

#### Scenario: SCN-COVER-ART-003-H — A playlist cover is user-owned

- **WHEN** an image is attached as a playlist cover
- **THEN** the image and its backing file are owned by the playlist's owner

### Requirement: REQ-COVER-ART-008 — Naming a cover needs the write and the image

Naming a cover in a creation or a metadata update SHALL require the action that admits that write and `View` on the
image it names. `View` SHALL come from owning the image or from its holder; a grant naming the image SHALL NOT confer
it. The pair SHALL be all-of, and the request SHALL apply nothing when either refuses. A cover the caller may not view
SHALL answer `409 Conflict`, indistinguishable from a cover that names no image (`REQ-API-013`).

#### Scenario: SCN-COVER-ART-008-A — An unviewable cover is refused

- **WHEN** a caller may write a resource's metadata but may not view the image its cover names
- **THEN** the system answers `409 Conflict` and applies nothing

#### Scenario: SCN-COVER-ART-008-B — Both actions allow

- **WHEN** a caller holds the write action and may view the named image
- **THEN** the cover is stored

#### Scenario: SCN-COVER-ART-008-C — An asset grant does not admit the cover

- **WHEN** a caller holds a grant naming the image but may not read it through its holder
- **THEN** the system answers `409 Conflict` and applies nothing

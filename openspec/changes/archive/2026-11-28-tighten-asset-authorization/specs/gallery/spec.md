# Spec Delta

## MODIFIED Requirements

### Requirement: REQ-GALLERY-007 — Add an item to a gallery

Adding an item SHALL require the `CreateChild` action on the gallery and ownership of the backing file's typed asset,
which SHALL have no holder. The request SHALL name the backing file identifier and the declared medium type. The system
SHALL resolve the orphan typed asset, append it at the next position, set the item as its single holder, transfer its
ownership to the gallery's owner, advance the last-modified time and answer `201 Created` with a `Location`. An asset
that already has a holder or a scope conflict SHALL answer `409`; a missing or unowned asset `422`.

#### Scenario: SCN-GALLERY-007-A — An image is added

- **WHEN** a caller that may add items adopts an orphan image by its backing file identifier
- **THEN** the system returns `201 Created` with the item and a `Location`
- **AND** the image is owned by the gallery's owner

#### Scenario: SCN-GALLERY-007-B — A video is added

- **WHEN** a caller that may add items adopts an orphan video by its backing file identifier
- **THEN** the system returns `201 Created` with the item and a `Location`
- **AND** the video is owned by the gallery's owner

#### Scenario: SCN-GALLERY-007-C — The item is appended

- **WHEN** the gallery already holds items
- **THEN** the new item is placed after the last existing item

#### Scenario: SCN-GALLERY-007-D — The medium is already assigned

- **WHEN** the named image or video already has a holder
- **THEN** the system returns `409 Conflict` and creates nothing

#### Scenario: SCN-GALLERY-007-E — The medium is missing or unowned

- **WHEN** no typed row matches the backing file, or the caller does not own the orphan
- **THEN** the system returns `422 Unprocessable Content` and creates nothing

#### Scenario: SCN-GALLERY-007-F — The caller may not add an item

- **WHEN** the caller may view the gallery but `CreateChild` refuses
- **THEN** the system returns `403 Forbidden` and creates nothing

#### Scenario: SCN-GALLERY-007-G — A cover image is not gallery media

- **WHEN** the named image is `LIBRARY` artwork
- **THEN** the system returns `409 Conflict` and creates nothing

#### Scenario: SCN-GALLERY-007-H — Another caller's upload is not adoptable

- **WHEN** the named orphan belongs to another caller
- **THEN** the system returns `422 Unprocessable Content` and creates nothing

### Requirement: REQ-GALLERY-012 — A gallery and its items are resources under the library

A gallery SHALL be a resource whose authorization parent is the library. Each gallery item SHALL be a resource whose
authorization parent is its gallery. A gallery item's image or video SHALL be a resource whose authorization parent is
that item and whose owner is the gallery's owner. The `GALLERY_COLLECTION` surface SHALL NOT become a parent.

#### Scenario: SCN-GALLERY-012-A — A gallery follows the library

- **WHEN** a gallery is created
- **THEN** its authorization parent is the library

#### Scenario: SCN-GALLERY-012-B — An item follows its gallery

- **WHEN** an item is added to a gallery
- **THEN** its authorization parent is that gallery

#### Scenario: SCN-GALLERY-012-C — The surface is not the parent

- **WHEN** a gallery is created through `GALLERY_COLLECTION`
- **THEN** the surface is not the gallery's authorization parent

#### Scenario: SCN-GALLERY-012-D — The item holds its medium

- **WHEN** an item adopts an image or video
- **THEN** the medium's authorization parent is the item and its owner is the gallery's owner

# Spec Delta

## ADDED Requirements

### Requirement: REQ-AUTHORIZATION-043 — Every account carries an administration grant

Creating a `User` resource SHALL store an `Admin` role grant of `Owner` with child kind `All` and effect `Allow` on that
resource, in the same unit of work that creates the account, so an Admin administers an account without a per-account
share. The grant SHALL NOT be removable through any endpoint (`REQ-AUTHORIZATION-035`).

#### Scenario: SCN-AUTHORIZATION-043-A — A created account carries its administration grant

- **WHEN** an account is created
- **THEN** its `User` resource holds the `Admin` `Owner` allow grant and no call stored it

#### Scenario: SCN-AUTHORIZATION-043-B — The grant lets an Admin reach the account

- **WHEN** an Admin reads, updates or deletes a Standard account
- **THEN** the seeded grant on that account's `User` resource allows the action

## MODIFIED Requirements

### Requirement: REQ-AUTHORIZATION-004 — Authorization parents are single, acyclic and bounded

A resource SHALL have at most one authorization parent. A decision SHALL NOT walk more than 32 authorization-parent
edges and SHALL visit each resource on the chain at most once, so a stored cycle or an over-long chain never contributes
an edge beyond the bound.

#### Scenario: SCN-AUTHORIZATION-004-A — The bound admits 32 edges

- **WHEN** a resource sits 32 authorization-parent edges below the instance root
- **THEN** the decision reaches the root

#### Scenario: SCN-AUTHORIZATION-004-B — The bound refuses 33 edges

- **WHEN** a chain holds 33 edges and the only allowing grant is on the instance root
- **THEN** the decision stops at the 32nd edge and denies

#### Scenario: SCN-AUTHORIZATION-004-C — A cycle is refused

- **WHEN** a stored chain forms a cycle
- **THEN** the walk terminates after visiting each resource once and the decision uses only what it visited

### Requirement: REQ-AUTHORIZATION-035 — Role grants are seeded and immutable over HTTP

Role grants SHALL be seeded by the migration for every existing entity and by the creation of the resource they govern,
and SHALL NOT be editable through any HTTP endpoint. The resource permission endpoint SHALL accept only user principals;
a grant naming a role SHALL answer `422 Unprocessable Content`.

A role grant SHALL stop at a private boundary: when the addressed resource or a resource between it and the role grant's
own resource is `PRIVATE`, the role grant SHALL NOT apply. A user grant is a per-resource share and SHALL NOT be stopped
by a private boundary.

#### Scenario: SCN-AUTHORIZATION-035-A — A role grant cannot be written

- **WHEN** a replacement names a role principal
- **THEN** the system answers `422 Unprocessable Content`

#### Scenario: SCN-AUTHORIZATION-035-B — The seeded role applies

- **WHEN** a user with no per-resource grant reads a resource its role reaches
- **THEN** the seeded role grant decides

#### Scenario: SCN-AUTHORIZATION-035-C — A role grant stops at a private resource

- **WHEN** a role grant is on an ancestor and the addressed resource or an intermediate resource is `PRIVATE`
- **THEN** the role grant does not apply, while a user grant on the private resource still does

### Requirement: REQ-AUTHORIZATION-038 — Denials are uniform and concealed

A caller that cannot `Discover` or `ViewMetadata` the addressed resource SHALL receive `404 Not Found`. A caller that
can read it but may not modify it SHALL receive `403 Forbidden`. An administration denial SHALL receive `403 Forbidden`,
including a read of an account or of the account collection, because an account surface is administration rather than a
concealed read.

#### Scenario: SCN-AUTHORIZATION-038-A — A hidden resource is concealed

- **WHEN** a caller cannot discover a private gallery
- **THEN** the system answers `404 Not Found`

#### Scenario: SCN-AUTHORIZATION-038-B — A visible write is revealed

- **WHEN** a caller can view a public playlist but may not edit it
- **THEN** the system answers `403 Forbidden`

#### Scenario: SCN-AUTHORIZATION-038-C — An account read is administration

- **WHEN** a caller with no grant on another account's `User` resource reads that account
- **THEN** the system answers `403 Forbidden` rather than concealing it as `404 Not Found`

### Requirement: REQ-AUTHORIZATION-039 — A filtered listing is not a denial

A listing SHALL return only the resources the caller may discover. A listing whose gate is a collection resource SHALL
instead decide `Discover` once on that collection and then return every item it holds.

#### Scenario: SCN-AUTHORIZATION-039-A — A listing is filtered

- **WHEN** a caller may discover only some films, albums or stored files
- **THEN** each listing returns only the items the caller may discover

#### Scenario: SCN-AUTHORIZATION-039-B — A gated collection is not filtered

- **WHEN** a caller holding `Discover` on the account collection lists the accounts
- **THEN** every account appears, because the collection gate decided the listing

### Requirement: REQ-AUTHORIZATION-041 — A placed asset is owned by its scope owner

An asset SHALL be owned by the owner of its **Asset scope**: the **Root Admin** for `LIBRARY` scope and the owning user
for `USER` scope. An uploaded asset SHALL be an orphan owned by its uploader until it is adopted. Adoption SHALL
transfer ownership to the scope owner once.

#### Scenario: SCN-AUTHORIZATION-041-A — A gallery image is owned by the gallery owner

- **WHEN** an item is added to a gallery
- **THEN** its image or video and the backing file are owned by the gallery's owner

#### Scenario: SCN-AUTHORIZATION-041-B — A catalogue cover is owned by the Root Admin

- **WHEN** an image the uploader owns is attached as a catalogue cover
- **THEN** the image and its backing file are owned by the Root Admin and the uploader no longer owns them

#### Scenario: SCN-AUTHORIZATION-041-C — An orphan upload is owned by its uploader

- **WHEN** an upload completes and the asset is not adopted
- **THEN** the image, video or audio and the backing file are owned by the uploader

#### Scenario: SCN-AUTHORIZATION-041-D — Adoption transfers ownership once

- **WHEN** an orphan is adopted for the first time
- **THEN** the adopting holder becomes its owner and a second adoption is refused (`REQ-AUTHORIZATION-042`)

## REMOVED Requirements

### Requirement: REQ-AUTHORIZATION-037 — The migration drops the scope model and rebuilds the resource graph

**Reason**: A migration is not externally observable behaviour: the requirement asserts the mechanics of a one-time
table rebuild that shipped in 0.39.0 and can never be false again for any install, and its second scenario restates the
resource-row invariant `REQ-AUTHORIZATION-001` already owns.

**Migration**: No action. `REQ-AUTHORIZATION-001` continues to require that every authorizable entity is a resource, and
the datastore keeps that true for every entity created after the rebuild.

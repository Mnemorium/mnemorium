# Permissions

This guide explains how Mnemorium decides whether a caller may perform an action. It describes the
**resource-and-grant** engine: every authorizable thing is a resource, every share is a grant, and every denial has a
reason. Each capability owns the binding between its operations and the actions they require; the `authorization`
capability owns the engine and the meaning of holding an action, and is the normative contract
(`openspec/specs/authorization/spec.md`). This guide is the human explanation and carries the canonical tree diagram.

The old scope model (`ALL`, `PUBLIC_OR_OWNED`, `OWNED`, `LISTED`, `NONE`) is gone. There is no per-action scope and no
per-user permission override: a grant names a **principal**, a **resource** and a **resource role**.

## Resource tree

Every authorizable entity is a resource. Each resource has exactly one **authorization parent** (a solid arrow), which
is the only edge that inherits a full resource role. `AlbumMember`, `PlaylistEntry` and `GroupMember` are **resource
relations** (dashed arrows). `AlbumMember` is a containment edge and may lend read access; `PlaylistEntry` and
`GroupMember` are reference and credit edges and lend nothing. No relation ever becomes an authorization parent.

A typed asset (`Image`, `Video`, `Audio`, `File`) is readable only through its **holder**, which is its authorization
parent: the film, show, season, album, gallery item, playlist, recording or typed asset that names it. A grant naming
the asset itself grants nothing, and the asset's own visibility is not consulted.

```plantuml
@startuml
skinparam linetype ortho
skinparam componentStyle rectangle
skinparam nodesep 30
skinparam ranksep 45

' Authorization parent: the single edge that inherits a full resource role.
Instance --> Library
Instance --> User
Instance --> Upload
Instance --> UserCollection
Instance --> UploadCollection

Library --> Catalogue
Library --> Gallery
Library --> MusicPlaylist
Library --> GalleryCollection
Library --> PlaylistCollection

Catalogue --> Movie
Catalogue --> Series
Catalogue --> MusicGroup
Catalogue --> MusicAlbum

Series --> Season
Season --> Episode

MusicAlbum --> MusicMedium
MusicMedium --> MusicRecording

Gallery --> GalleryItem
GalleryItem --> Image
GalleryItem --> Video

Movie --> Video
Episode --> Video
MusicRecording --> Audio

Image --> File
Video --> File
Audio --> File
Upload --> File

' Resource relations: read-lending only, never an authorization parent.
MusicPlaylist ..> MusicRecording : PlaylistEntry
MusicAlbum ..> MusicRecording : AlbumMember
MusicGroup ..> MusicAlbum : GroupMember

note right of File
  A File has exactly one parent:
  Image, Video, Audio or Upload.
end note

note bottom of MusicRecording
  Solid = authorization parent (full role inheritance).
  Dashed = resource relation (Discover, ViewMetadata, View, Stream only).
end note
@enduml
```

A typed asset attaches to the resource it belongs to: a film's video and artwork to the film, an episode's video to the
episode, an album's artwork to the album, a playlist's cover to the playlist, a recording's audio to the recording. The
diagram shows the common cases; each resource still has exactly one solid parent, and an asset's holder is set once and
never moves to another holder. An upload is an **orphan** owned by its uploader until it is adopted; adoption sets the
holder and transfers ownership to the scope owner. Naming an asset in a write needs `View` on that asset as well as the
action that admits the container write, so a caller may attach only the artwork it could read. A catalogue cover image
backs exactly one catalogue resource, and a `USER` image backs one gallery item or one playlist cover.

### Creation surfaces

Four resources exist only so a `CreateChild` grant has something to attach to. They hold no content child and never
parent one:

| Surface              | Admits                                |
| -------------------- | ------------------------------------- |
| `GalleryCollection`  | A gallery under the library           |
| `PlaylistCollection` | A playlist under the library          |
| `UploadCollection`   | An upload under the instance          |
| `UserCollection`     | A Standard account under the instance |

The surface carries the `CreateChild` grant; the created child's authorization parent is the surface's parent. A surface
therefore parents no content and never reaches the content it admits.

### Containment lends read access; reference and credit edges do not

`AlbumMember` is containment. It lends `Discover`, `ViewMetadata`, `View` and `Stream` from its album to its target and
the target's authorization-parent descendants when the caller holds that action on the album. It never lends `Download`,
`CreateChild`, `EditMetadata`, `ReplaceMedia`, `Share`, `ManagePermissions` or `Delete`. A matching `Deny` still wins.

`PlaylistEntry` and `GroupMember` are reference and credit edges. They lend nothing: a playlist no longer makes an
unreadable recording readable, and a group no longer lends read to its albums.

In practice:

- A caller who may view a playlist sees only the tracks the playlist owner may read, and reading the playlist never
  grants a recording the caller cannot read through its own holder.
- A caller who may view an album can read and stream its `AlbumMember` recordings.
- A caller who may view a music group reads the group itself and only the albums it may read through their own holder.
- A deny on the recording or its holder still blocks the listen, whatever an album membership lends.

A playlist stores only recordings its owner may read. A permission, deny, visibility, role or placement change that
removes that access removes the affected playlist tracks in the same transaction, advances the playlist's last-modified
time and compacts the remaining indices. No background pass repairs a playlist. A public playlist may therefore show a
viewer fewer tracks than its owner sees.

## Principals and grants

A **principal** is a user, a role (`Standard` or `Admin`), or the root. A **grant** carries a principal, a resource, a
resource role, a child kind and an effect:

```text
Grant {
  principal:     User(id) | Role(Standard | Admin) | Root
  resource:      Resource
  role:          Viewer | Downloader | Contributor | Editor | Manager | Owner
  child_kind:    All | Gallery | MusicPlaylist | Upload | Movie | Series | Season | Episode |
                 MusicAlbum | MusicMedium | MusicRecording | MusicGroup | GalleryItem | Image |
                 Video | Audio | File | User | Admin
  effect:        Allow | Deny
}
```

Grants are not time-limited in this version. A role grant is seeded by the migration and cannot be edited through HTTP;
the permission API edits user and per-resource grants. A user grant may not name `Owner` or `ManagePermissions`; a
seeded role grant may carry `Owner`. The root is implicit and never stored, and a grant naming the root is refused. A
grant naming an asset kind (`IMAGE`, `VIDEO`, `AUDIO` or `FILE`) is refused with `422 Unprocessable Content` and stores
nothing: only the asset's holder decides.

A role grant is broad, so it stops at a `Private` resource: a private resource between the addressed resource and the
role grant's own resource, including the addressed resource itself, blocks the role grant. A user grant is a
per-resource share and crosses that boundary. This is why a private album removes the catalogue role's read access to
its recordings, while a user share of that album still reaches them. A visibility change on a resource below a role
grant can therefore remove access, and a playlist that held the recording prunes it.

## Actions and resource roles

| Action              | What it allows                                            |
| ------------------- | --------------------------------------------------------- |
| `Discover`          | Know that the resource exists and include it in a listing |
| `ViewMetadata`      | Read its metadata without its content                     |
| `View`              | Read its rendered content                                 |
| `Stream`            | Play its audio or video                                   |
| `Download`          | Retrieve its original bytes                               |
| `CreateChild`       | Create a child of the named `ChildKind`                   |
| `EditMetadata`      | Change its metadata (never visibility or ownership)       |
| `ReplaceMedia`      | Replace its binary content                                |
| `Share`             | Add or revoke `Viewer`/`Downloader` grants                |
| `ManagePermissions` | Change visibility and replace the complete user grant set |
| `Delete`            | Delete it                                                 |
| `ChangeRole`        | Change a user's role (root only)                          |
| `ReplaceCredential` | Replace a credential (root only)                          |

A **resource role** is a bundle of actions:

| Role          | Actions                                       |
| ------------- | --------------------------------------------- |
| `Viewer`      | `Discover`, `ViewMetadata`, `View`, `Stream`  |
| `Downloader`  | `Viewer`, `Download`                          |
| `Contributor` | `Viewer`, `CreateChild`                       |
| `Editor`      | `Contributor`, `EditMetadata`, `ReplaceMedia` |
| `Manager`     | `Editor`, `Share`, `Delete`                   |
| `Owner`       | `Manager`, `ManagePermissions`                |

`Owner` is implicit from ownership and is never a user grant; a seeded role grant may carry it. `ManagePermissions` is
never grantable: it comes from ownership, the Admin role preset on the catalogue and user accounts, or the root.
`ChildKind::Admin` is root-only and is never grantable: it exists in the domain kind and in a seeded role grant, while
the wire vocabulary a request carries does not name it, so a request that does is rejected.

## Visibility

Visibility is a coarse resource-level grant, not a second permission system.

| Visibility   | What authenticated callers get                                      |
| ------------ | ------------------------------------------------------------------- |
| `Private`    | Nothing; the owner and explicit grants decide                       |
| `Restricted` | `Discover` and `ViewMetadata`; content needs a grant                |
| `Public`     | The `Viewer` actions; download, edit, share and delete need a grant |

No visibility implies `Download`, `EditMetadata`, `Share` or `Delete`. Visibility is not inherited: a `Private`
recording inside a `Public` album stays private unless the caller holds `View` on the recording's holder. A `Deny` beats
visibility. `Public` applies to authenticated callers until an anonymous route exists. A gallery's and a playlist's
`is_public` representation mirrors the stored visibility: changing it through the permission endpoint moves both, except
for the seeded default gallery, whose flag stays fixed.

## Ownership

The **owner** is the nearest non-null `owner_id` on the resource or its authorization-parent chain. The owner holds the
implicit `Owner` role, which reaches the resource and its descendants. A gallery owner therefore owns its gallery items;
a playlist owner owns its tracks' placements.

A placed typed asset belongs to its **Asset scope** owner: the **Root Admin** for `LIBRARY` scope and the owning user
for `USER` scope (the gallery owner for gallery media, the playlist owner for a playlist cover). An upload is an orphan
owned by its uploader until adopted; adoption transfers ownership once. `file.user_id` stays the uploader as
**provenance**, while the resource owner is the authorization owner, so the two intentionally diverge for a placed
asset.

The catalogue (`Catalogue`, `Movie`, `Series`, `Season`, `Episode`, `MusicAlbum`, `MusicMedium`, `MusicRecording`,
`MusicGroup`) has no owner. Its reach is decided by the seeded role grants, visibility and explicit grants. A Standard
User cannot edit or privatise it by default; an Admin can, through `ManagePermissions` on the catalogue.

## Root, uploads and accounts

The **root** is user `0`. It is an implicit owner on every resource, bypasses every deny and has no stored grants. The
one exception is an upload, which is owner-only for every caller, including the root.

| Rule                                    | Who may do it                                                          |
| --------------------------------------- | ---------------------------------------------------------------------- |
| Create an Admin                         | Root only                                                              |
| Change a role                           | Root only                                                              |
| Replace a credential                    | Root only                                                              |
| Create/update/delete a Standard account | Root, or an Admin                                                      |
| Read/update/delete an Admin account     | Root only (a non-root Admin cannot touch another Admin)                |
| Modify or delete the root account       | Nobody                                                                 |
| Curate the catalogue                    | Root, or an Admin through `ManagePermissions` on `Catalogue`           |
| Share an owned resource                 | Its owner, or a `Manager`/`ManagePermissions` holder                   |
| Change visibility                       | Its owner through `ManagePermissions`; Root; an Admin on the catalogue |
| Read its own account                    | Its owner, regardless of grants                                        |

## How a decision is made

For one action on one resource, in order:

1. **Upload owner-only.** An upload is readable, writable and completable only by its owner. The root is not exempt.
2. **Root.** The root is allowed every other action.
3. **Asset holder.** A typed asset is allowed only when the caller owns it or its holder allows the action recursively.
   A grant on the asset and the asset's own visibility are not consulted; an orphan is owner-only.
4. **Own-account read.** A caller reads its own `User` resource regardless of grants.
5. **Deny.** Any matching `Deny` wins, whether it is on the resource, an ancestor or a role.
6. **Allow.** Any matching `Allow` wins: a grant, the implicit owner, the seeded role, the visibility, or a containment
   relation's read lend.
7. **Default deny.** No matching allow denies.

The authorization-parent chain is single, acyclic and capped at 32 edges. The decision reads the resource, its chain and
the matching grants in one transaction. A storage error or a malformed row denies.

A decision returns an **explanation**: whether it allowed, the reason (root, owner, visibility, grant, relation, deny or
default), the matching grants, the denying grant, the path and the visibility. Ordinary callers never see grant
internals.

## Denials

| Situation                                    | Response           |
| -------------------------------------------- | ------------------ |
| The caller cannot discover the resource      | `404 Not Found`    |
| The caller can read it but may not modify it | `403 Forbidden`    |
| The caller lacks an administration action    | `403 Forbidden`    |
| The token names a deleted account            | `401 Unauthorized` |

Every denial emits exactly one `authz_failed` security event naming the actor, the action and the target; the `logging`
capability's security-event catalog (`openspec/specs/logging/spec.md`, `REQ-LOGGING-013` and `REQ-LOGGING-010`) declares
those fields, the closed value vocabulary and the event's trigger. A listing that drops an item is not a denial and
emits nothing.

## Permission API

Every permission endpoint lives under `/api/v1/identity`. Nothing permission-related lives under `/user`, `/library` or
`/asset`.

| Method   | Route                                                        | Who may call it                                |
| -------- | ------------------------------------------------------------ | ---------------------------------------------- |
| `GET`    | `/identity/permission[?user_id={id}]`                        | Self, or `ManagePermissions` on that `User`    |
| `GET`    | `/identity/permission/resource/{kind}/{id}`                  | `Share` or `ManagePermissions` on the resource |
| `PUT`    | `/identity/permission/resource/{kind}/{id}`                  | `ManagePermissions` on the resource            |
| `POST`   | `/identity/permission/resource/{kind}/{id}/share`            | `Share` or `ManagePermissions` on the resource |
| `DELETE` | `/identity/permission/resource/{kind}/{id}/share/{grant_id}` | `Share` or `ManagePermissions` on the resource |

The user summary returns the effective permissions. Omit `user_id` to describe the caller. Add `resource_kind`,
`resource_id` and `action` together to receive the explanation for one decision; the full explanation is returned only
to a caller holding `ManagePermissions`. `resource_kind` and `action` take their values from the closed vocabulary the
specification publishes.

`PUT` replaces the visibility and the complete **user** grant set atomically. Seeded role grants are never edited here.
`POST /share` accepts only `Viewer` and `Downloader` `Allow` grants; it cannot escalate or deny. Its `effect` member is
optional — absent means `ALLOW`; only `ALLOW` is accepted, and `DENY` answers `422 Unprocessable Content`.

### Examples

Share a playlist with one user as a viewer:

```http
POST /api/v1/identity/permission/resource/MUSIC_PLAYLIST/12/share
Authorization: Bearer <token>
Content-Type: application/json

{
  "principal": { "kind": "USER", "id": 5 },
  "role": "VIEWER"
}
```

The user can now discover and read the playlist, but only the tracks its owner may read are returned; the
`PlaylistEntry` relation lends no access to a recording the user cannot read through its own holder. The user cannot
edit, download, re-share or delete the playlist.

Protect one recording from everybody but its owner:

```http
PUT /api/v1/identity/permission/resource/MUSIC_RECORDING/42
Authorization: Bearer <token>
Content-Type: application/json

{
  "visibility": "PRIVATE",
  "grants": [
    { "principal": { "kind": "USER", "id": 5 }, "role": "VIEWER", "effect": "ALLOW" }
  ]
}
```

Make a gallery public:

```http
PUT /api/v1/identity/permission/resource/GALLERY/9
Authorization: Bearer <token>
Content-Type: application/json

{ "visibility": "PUBLIC", "grants": [] }
```

Ask why a user cannot read an album:

```http
GET /api/v1/identity/permission?user_id=5&resource_kind=MUSIC_ALBUM&resource_id=21&action=view
Authorization: Bearer <root-or-manager-token>
```

The response carries the decision and its explanation. An ordinary caller reading its own summary receives the effective
permissions, not the grant internals.

## Migration

The old `permission` and `permission_resource` tables are dropped. The migration creates `resource`, `resource_relation`
and `grant`, backfills one resource row per existing entity, seeds the `Standard` and `Admin` role grants, and discards
every old scope override. There is no translation: a `gallery.read: ALL` override has no faithful grant equivalent, and
the project is pre-release.

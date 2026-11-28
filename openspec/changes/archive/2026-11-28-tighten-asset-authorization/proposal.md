# Proposal

## Why

An asset's access is currently additive: a grant on the asset itself, a playlist reference, or a group membership can
make a cover, a track or a gallery image readable even when the resource that contains it is not. Gallery media and
covers also split ownership between the uploader and the container, and a `LIBRARY` cover may back several works. The
result is that "who may see this cover" depends on mutable edges rather than on the album, movie or show it belongs to.
The next change, storing provider artwork as a cover, cannot be modelled safely until this is fixed.

## What Changes

- **One holder per asset.** An `IMAGE`, `VIDEO`, `AUDIO` or `FILE` is readable only when the caller is the root, owns
  it, or its **authorization parent** — or a containment relation — allows the action. A grant on the asset itself
  grants nothing. **BREAKING**: the resource-permission and share endpoints reject asset kinds.
- **Relations split by nature.** `AlbumMember` stays a containment edge that may lend read; `PlaylistEntry` and
  `GroupMember` become reference and credit edges that lend nothing. **BREAKING**: a playlist no longer makes an
  unreadable recording readable, and a group no longer lends read to its albums.
- **Ownership follows the scope.** A placed asset is owned by its scope owner — the gallery or playlist owner for `USER`
  scope, the **Root Admin** for `LIBRARY` scope. An upload is an orphan until adopted; adoption is one-time and
  immutable. **BREAKING**: attaching an upload to a gallery or a cover transfers ownership.
- **One referrer per cover.** A catalogue cover image backs one catalogue resource. A user image already backs one
  gallery item or one playlist cover. **BREAKING**: an existing shared `LIBRARY` cover is reduced to one referrer.
- **A playlist stores only readable tracks.** Adding still requires `ViewMetadata` on the recording. Any permission or
  placement change that removes that access removes the affected playlist tracks in the same transaction; there is no
  background reconciler. A playlist read returns only the caller's readable subset.
- **Structural enforcement.** An asset's parent is set once and cannot move to another holder, and a trigger rejects a
  second cover referrer. The existing asset-scope triggers stay.
- **Observable consequences.** `/asset/file` follows the holder, and an `ENRICHED` file is not exempt. A public playlist
  may show a viewer fewer tracks than its owner sees.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `authorization`: relations split by nature, the holder gate, asset grants refused, ownership by scope, one holder and
  an immutable parent.
- `music`: a playlist stores only readable tracks, prunes on an access change, returns a per-viewer subset, and a
  playlist reference lends nothing.
- `gallery`: adoption of an orphan asset, the gallery owner owning it, and one holder per item.
- `cover-art`: one referrer per cover image, `View` on a cover meaning owner or holder, and cover ownership by scope.
- `file`: the stored-file collection and single read follow the holder gate.

## Impact

- Authorization engine and resource repository (`src/lib/domain/service/authorization_engine.rs`,
  `src/lib/infrastructure/outbound/sqlx/resource_repository.rs`), permission use cases
  (`src/lib/application/use_case/permission.rs`), and grant validation.
- Music playlist use cases and repository (`get_playlist`, `get_playlist_track`, `remove_playlist_track`,
  `put_album_track`, `update_playlist`), plus the permission and role mutations that trigger a prune.
- Gallery `add_gallery_item` and the delete paths; cover attach in the movie, series, season, album and group use cases.
- Asset listing (`list_files`) and the typed-asset content reads, which inherit the gate from the engine.
- Migrations: an asset-parent immutability trigger, a cover-cardinality trigger, and a backfill for an existing shared
  `LIBRARY` cover.
- Documentation: `docs/Permissions.md`, the glossary entries `Resource relation` and `Cover art`,
  `docs/development/EntityRelationshipDiagram.md`, the affected business use cases, and the traceability report.
- Follow-on changes, out of scope here: `replace-infer-with-domain-detector`, then `store-provider-artwork`, which
  relies on the holder rule this change establishes.

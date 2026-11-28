# Design

## Context

See `proposal.md` for motivation and the delta specs for the required behavior. The current engine decides one action on
one resource by collecting grants on the resource and its **Authorization parent** chain, checking a local
**Visibility**, and lending read through every **Resource relation**. It is additive with deny-override. Assets are
ordinary resources: a **Grant** naming an **Image** or a **File** can allow it, and a **Playlist entry** or **Group
credit** can lend it.

Two ownership paths coexist today. `complete_upload` creates the file and typed asset owned by the uploader with no
parent; `add_gallery_item` then reassigns the typed asset's owner to `file.user_id` and its parent to the gallery item.
Catalogue covers are attached without reparenting at all, so a cover uploaded by one user is parentless and readable
only by its uploader, while `REQ-AUTHORIZATION-025-A` assumes it follows the album. `REQ-COVER-ART-003` also permits a
`LIBRARY` image to back several covers, which the single-parent model cannot express with one audience per cover.

## Goals / Non-Goals

**Goals:**

- One decision rule for assets: root, owner, or holder; no independent asset grant.
- Relations split by nature, with only containment lending read.
- Ownership by **Asset scope**, with one-time adoption of an orphan.
- One holder and one referrer per asset, enforced structurally.
- A playlist that stores only what its owner can read, pruned in the transaction that removes access.
- A `/asset/file` listing that inherits the holder gate without a handler-specific branch.

**Non-Goals:**

- Storing provider artwork, which is the follow-on `store-provider-artwork` change.
- Removing `infer`, which is the follow-on `replace-infer-with-domain-detector` change.
- A background reconciler, a dirty flag or an outbox. The user chose mutation-time repair.
- Orphan cleanup for cleared or replaced covers; a later issue.
- Multiple authorization parents or a lattice.

## Decisions

### D1 — Asset decisions are `root OR owner OR holder`

For a **Typed asset** (`IMAGE`, `VIDEO`, `AUDIO`, `FILE`) the engine stops consulting grants and visibility on the asset
itself. It allows only when:

```
caller is the root
OR caller owns the asset
OR the asset's holder allows the action (recursively)
```

The holder is the **Authorization parent**. `AlbumMember` containers may also supply the holder decision for a
recording, because a recording genuinely lives on more than one album. The asset's `Private` visibility stays, but it is
not consulted.

Alternatives rejected:

- **Keep additive grants on assets.** A single image can then be shared without its album, which is the leak.
- **Require every ancestor to allow (full intersection).** Multi-container recordings and the once-public catalogue make
  this unusable, and it is not what "the holder decides" means.
- **Add a new decision reason for the holder.** The holder chain already produces `root`, `owner`, `grant`, `visibility`
  or `default`; the explanation keeps the path, so no new reason is needed.

The existing `Upload` owner-only rule stays before the asset rule.

### D2 — Relations carry their nature in the domain

`ResourceRelationKind` gains `is_containment()`: `AlbumMember` is containment; `PlaylistEntry` is a reference and
`GroupMember` a credit. `RelationSource` carries the kind, and the engine lends only for containment. The repository
continues to load every relation; the rule stays in the domain rather than in the SQL adapter.

Alternatives rejected:

- **Filter `PLAYLIST_ENTRY` and `GROUP_MEMBER` in the repository query.** Simpler, but it puts a domain rule in an
  adapter and hides it from the engine's tests.
- **Delete the relation rows.** They are still needed for sequencing and group listing.

The group read stays a normal read of the group and its albums, filtering albums the caller may not view; it no longer
gets a read lend from the group.

### D3 — Ownership by scope, adoption from an orphan

`AssetScope` already names `Library` and `User`. The owner is:

- `Library` → the **Root Admin**;
- `User` → the owning user (the gallery owner for gallery media, the playlist owner for a playlist cover).

An upload creates an **orphan**: the file, typed asset and their resources are owned by the uploader and have no
authorization parent. Adoption is one operation that sets the holder and transfers ownership to the scope owner.

`file.user_id` remains **provenance** and keeps naming the uploader. `resource.owner_id` becomes the authorization
owner. The two intentionally diverge for a placed asset. `add_gallery_item`, the cover attach paths and `backing_file`
must stop copying `file.user_id` into the resource owner for a placed asset; an orphan still uses it.

Alternatives rejected:

- **Keep the uploader as owner and rely on the holder gate.** The owner exception would let an uploader read an image in
  someone else's private gallery — a second path.
- **Copy the bytes on adoption.** It duplicates bytes and defeats the one-image-per-file uniqueness.

### D4 — The holder is set once and cannot move

A new trigger on `resource`, `BEFORE UPDATE OF auth_parent_id`, rejects a change from one non-null holder to a different
non-null holder for an asset kind. `NULL → holder` is adoption; `holder → NULL` is allowed only for the detach path when
a typed row is deleted. A later re-adoption of the resulting orphan is allowed; the asset still has at most one holder
at any time. If a lifetime lock is ever wanted, add a `holder_locked` flag rather than overloading `NULL`.

Alternatives rejected:

- **Application-only enforcement.** A future attach path or a direct DB write could move the asset.
- **A second parent.** `REQ-AUTHORIZATION-004` forbids it and the chain would stop being a tree.

The cover tables still allow a second `cover_image_id` to name the image with a different parent; the referrer triggers
in D5 close that.

### D5 — One referrer per cover

The holder rule gives one referrer for any attach path that sets the parent. As defence in depth, add a trigger per
catalogue cover table (`movie`, `series`, `season`, `music_album`, `music_group`) on insert and update that rejects an
image already named by another cover row. A playlist cover is already unique through `uq_music_playlist_cover_image_id`;
gallery media is already unique through `uq_gallery_item_image_id` and `uq_gallery_item_video_id`.

Alternative rejected:

- **A `cover_reference` table with `UNIQUE(image_id)`.** Cleaner in the long run, but it replaces five existing columns
  and is a larger schema change than this option needs. Record it as a later simplification if the triggers become
  unwieldy.

Existing data: because the schema is unreleased, edit the create/backfill migrations in place (`PERS-014`). The
authorization backfill keeps the lowest referencing catalogue row as the single referrer and clears any other
`cover_image_id`; a developer database is reset rather than migrated.

### D6 — The playlist invariant is repaired in the transaction that breaks it

The prune helper lives beside `cover_is_viewable` in the application layer:

```
prune_playlists_for(uow, OwnerScope) -> Result<(), ...>
  OwnerScope = User(id) | Users(ids) | All
  for each owner:
      for each playlist of the owner:
          authorize(owner, MusicRecording(recording_id), ViewMetadata)
          remove occurrences that refuse
          if any removed: apply_order(compacted), touch(last_modified_at), save
```

The permission use cases call it inside their existing transaction:

| Mutation                            | Owners                                                                |
| ----------------------------------- | --------------------------------------------------------------------- |
| `PutResourcePermission`             | the user principals in the new set; **all** when `visibility` changed |
| `RevokeShare`                       | the grant's user                                                      |
| `ShareResource`                     | none — an allow cannot reduce access                                  |
| `UpdateUser` role change            | that user                                                             |
| `PutAlbumTrack` move                | owners whose playlists reference the recording                        |
| album / medium / recording deletion | database cascade through `music_track`                                |

The permission and role use cases add the `LibraryUnitOfWork` bound; the concrete unit of work already spans contexts,
so this is one transaction, not a distributed one. This mirrors `delete_user`, which orchestrates across contexts in the
application layer.

Alternatives rejected:

- **A background reconciler.** The user rejected it; a missed path would then be permanent until the next mutation.
- **Removal on read.** A `GET` would write.
- **A dirty table plus a worker.** Still a background pass, with more moving parts.

Cost: a visibility change on the Catalogue or Library re-evaluates every playlist synchronously. Permission changes are
rare and a home library is small; the batch can be bounded later if measurement demands it.

### D7 — The playlist read is per viewer

`get_playlist`, `get_playlist_track` and the track collection authorize `ViewMetadata` on each recording for the caller
and return only the readable subset, re-indexed from zero. The owner sees the stored set because the invariant makes it
readable; a non-owner sees fewer tracks and a smaller count. An index a public viewer cannot read answers `404`, and the
track count is the visible count.

This is not a repair. It keeps a public playlist from leaking the name or ISRC of a track a viewer cannot read, without
writing on a read.

### D8 — `/asset/file` inherits the gate from the engine

`list_files` already calls `allows_many(..., Discover)` on the `FILE` resources. Once the holder gate is in
`Authorization::authorize`, the collection filters exactly like a single read, with no handler change. `get_file`,
`get_image` and the content routes already authorize the file, so they inherit it too.

An `ENRICHED` file is not special. Its holder is the image, whose holder is the album, so a caller who cannot read the
album does not discover or read the file. The `.covers/...` path may appear in a readable owner's collection; that is
accepted.

### D9 — Permission-change scope

`PutResourcePermission` can change visibility and user grants/denies. The affected owners are the user principals named
by the new set, plus every playlist owner when the visibility changes. `ShareResource` only adds an allow, so it needs
no prune. `RevokeShare` prunes the grant's user. A role change prunes that user. A `PutAlbumTrack` move prunes the
owners that reference the recording, resolved by `music_recording_id`.

A denormalized "dirty" set is not kept: computing the affected owners is cheap because the mutation already names the
principals or the recording.

### D10 — Structural enforcement summary

| Invariant                                             | Mechanism                                                       |
| ----------------------------------------------------- | --------------------------------------------------------------- |
| Asset parent cannot move to a different holder        | trigger on `resource` (D4)                                      |
| One catalogue cover referrer                          | triggers on the five cover tables (D5)                          |
| One gallery referrer                                  | existing unique indexes                                         |
| One `USER` referrer across gallery and playlist cover | existing indexes and scope triggers                             |
| Scope partition                                       | existing `enforce_asset_scope` triggers                         |
| No asset grant                                        | `build_grants`/`Grant` validation (D1, `REQ-AUTHORIZATION-034`) |
| Playlist stores only readable tracks                  | mutation-time prune (D6)                                        |

## Risks / Trade-offs

- **A missed mutation path leaves a stale playlist occurrence.** The read filter hides it, but the row survives until
  the next mutation. Mitigation: one test per path in D6 and a documented obligation in the music requirement.
- **No background repair.** A direct DB edit or a restored backup can violate the invariant. Accepted; the gate and the
  read filter still prevent a leak.
- **Visibility changes prune every playlist synchronously.** Rare, but a large library could make the permission write
  slower. Measure before adding batching; batching would be a reconciler in disguise.
- **Ownership transfer surprises a contributor.** Donating an upload to a gallery gives it to the gallery owner. This is
  the price of one access path; document it in `docs/Permissions.md` and the gallery use case.
- **`file.user_id` and the resource owner diverge.** Provenance and authorization are different facts. `delete_user`
  must transfer `file.user_id` without resetting a placed asset's resource owner; add a test for a placed asset owned by
  another user.
- **Re-adoption after detach.** `holder → NULL` is allowed for deletion; a later adoption re-places the asset. The spec
  says "at most one holder", not "never re-adopted". If strict lifetime locking is required, add a flag.
- **Shared existing covers.** The backfill keeps one referrer and clears the others; a retained developer database is
  reset. No shipped migration.
- **Recursive holder decisions.** The access bundle already carries the chain and relation sources, so the parent
  decision reuses the same data; there is no extra query. Collections evaluate one decision per row, as they already do.

## Migration Plan

1. Edit the create/backfill migrations in place (`PERS-014`): add the asset-parent and cover-referrer triggers; keep one
   referrer per catalogue cover; backfill placed-asset owners by scope.
2. Update the seed profiles and system fixtures so gallery images and covers carry the new owners and parents.
3. Deploy: the only client-visible API change is a `422` for a grant naming an asset kind; no route or payload shape
   changes.
4. Rollback: drop the new triggers and revert the engine; ownership and parent changes are not automatically reversible,
   so rollback is a fresh database.
5. Regenerate the traceability report and update `docs/Permissions.md`, the glossary entries `Resource relation` and
   `Cover art`, and the entity-relationship diagram.

## Open Questions

None that change the specs, the approach or the task breakdown. The per-table cover trigger versus a future
`cover_reference` table is a later simplification.

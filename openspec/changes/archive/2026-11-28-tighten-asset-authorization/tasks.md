# Tasks

## 1. Domain: relation nature and the asset decision

- [x] 1.1 Add `ResourceKind::is_asset()` in `src/lib/domain/model/resource.rs` for `IMAGE`, `VIDEO`, `AUDIO` and `FILE`,
      with a table test; verify `cargo test --lib domain::model::resource` passes.
- [x] 1.2 Add `ResourceRelationKind::is_containment()` (`AlbumMember` true; `PlaylistEntry` and `GroupMember` false)
      with a table test; verify the same module test passes.
- [x] 1.3 Carry the relation kind in `RelationSource` and lend read only for containment in `authorization_engine.rs`;
      write failing domain tests proving `SCN-AUTHORIZATION-003-A`, `-B`, `-C`, `-D` and `-E`, then implement; verify
      `cargo test --lib domain::service::authorization_engine` passes.
- [x] 1.4 Write failing engine tests for `SCN-AUTHORIZATION-025-A`, `-B`, `-C`, `-D`, `-E` and `-F`, then implement the
      asset gate (`root OR owner OR authorization parent`, with no asset grant or visibility); verify the engine tests
      pass.
- [x] 1.5 Write a failing grant-builder unit test, then reject an asset kind in `Grant` validation and the `PUT`/`POST`
      share paths with the `422` envelope (the wire scenario `SCN-AUTHORIZATION-034-F` is owned by task 2.5); verify
      `cargo test --lib application::use_case::permission` passes.
- [x] 1.6 Add an engine test that a holder decision keeps its authorization path and leaks no grant detail
      (`REQ-AUTHORIZATION-029`); verify it passes.

## 2. Migrations and structural invariants

- [x] 2.1 Add the asset-parent immutability trigger to the authorization migration; write a failing sqlx integration
      test for `NULL → holder`, `holder → NULL` and `holder → another holder` (refused); verify
      `cargo test --lib infrastructure::outbound::sqlx::resource_repository` passes.
- [x] 2.2 Add the cover-referrer triggers for `movie`, `series`, `season`, `music_album` and `music_group`; write
      failing sqlx tests for `SCN-COVER-ART-003-F` and the one-referrer backfill; verify the integration tests pass.
- [x] 2.3 Backfill placed-asset owners and parents in the create/backfill migrations (gallery media owner = gallery
      owner; catalogue cover owner = Root Admin; one cover referrer); update the seed profiles and system fixtures;
      verify the seeded profiles boot and the fixture assertions pass.
- [x] 2.4 Update `docs/development/EntityRelationshipDiagram.md` for the triggers and ownership (`PERS-011`); verify
      `script/rule_enforcer.sh check` passes the persistence rules.
- [x] 2.5 Add a system `@scenario("SCN-AUTHORIZATION-034-F")` for the `422` on an asset-kind grant; verify the
      authorization suite passes.

## 3. Ownership and adoption

- [x] 3.1 Assert that the upload path creates an orphan owned by the uploader (file, typed asset and resources) with no
      authorization parent; add or adjust the application test for `SCN-AUTHORIZATION-041-C`; verify it passes.
- [x] 3.2 Write failing application tests for `SCN-GALLERY-007-A`, `-B`, `-D`, `-E`, `-G`, `-H` and `SCN-GALLERY-012-D`,
      then change `add_gallery_item` to require an orphan owned by the caller, set the item as its holder and the
      gallery owner as its owner; verify the tests pass.
- [x] 3.3 Write failing application tests for `SCN-AUTHORIZATION-025-A`, `-D` and `SCN-AUTHORIZATION-041-B`, then
      reparent and re-own the cover image and file on attach (catalogue resources to the Root Admin, a playlist to its
      owner); verify the tests pass. The system cases in 3.6 own `SCN-COVER-ART-003-F`, `-G`, `-H` and
      `SCN-COVER-ART-008-C`.
- [x] 3.4 Keep `file.user_id` as provenance and the resource owner as the authorization owner in `backing_file` and
      `delete_user`; add a failing test for a placed asset owned by another user, then implement; verify it passes.
- [x] 3.5 Update `docs/Permissions.md` (holder gate, adoption, one referrer, provenance versus owner), `UseCases.md` for
      the gallery and cover flows, and the glossary entries `Resource relation`, `Cover art` and the new `Holder`;
      verify `devenv tasks run lint:md` and `fmt:md` pass.
- [x] 3.6 Add system cases for `SCN-COVER-ART-003-F`, `-G`, `-H` and `SCN-COVER-ART-008-C` through the album and
      playlist cover routes; verify the cover-art suite passes.

## 4. The playlist invariant and per-viewer read

- [x] 4.1 Write failing helper tests for removal, compaction, last-modified advance and `SCN-MUSIC-033-G`, then add
      `prune_playlists_for(OwnerScope)`; verify the helper tests pass.
- [x] 4.2 Wire `PutResourcePermission` to prune the named user principals and, on a visibility change, every owner;
      write failing tests for `SCN-MUSIC-033-B`, `-C`, `-F` and `-H`, including the rollback; verify they pass.
- [x] 4.3 Wire `RevokeShare` to prune the grant's user; write the failing test for `SCN-MUSIC-033-A`; verify it passes.
- [x] 4.4 Wire the role change in `UpdateUser` to prune that user; write the failing test for `SCN-MUSIC-033-D`; verify
      it passes.
- [x] 4.5 Wire `PutAlbumTrack` to prune the owners of playlists that reference the recording; write the failing test for
      `SCN-MUSIC-033-E`; verify it passes.
- [x] 4.6 Write failing tests for `SCN-MUSIC-021-D`, `SCN-MUSIC-022-C` and `SCN-MUSIC-023-A`/`-C`, then filter
      `get_playlist`, `get_playlist_track` and the track collection by the caller's `ViewMetadata` and re-index the
      view; verify the tests pass.
- [x] 4.7 Update `docs/Permissions.md`, the music use cases and the playlist glossary references for the invariant and
      the per-viewer read; verify the Markdown gates pass.

## 5. File listing and content reads

- [x] 5.1 Write the application test for the collection gate (the system cases in 5.2 own `SCN-FILE-004-D` and `-E`),
      then confirm `list_files` inherits the holder gate through `allows_many` and adjust only if the file decision
      needs its typed asset; verify the test passes.
- [ ] 5.2 Add system cases for `SCN-FILE-004-D`, `SCN-FILE-004-E` and `SCN-AUTHORIZATION-025-E`: attach a cover, deny
      the album to a Standard user, and verify `/asset/file` and the image content answer `404`; verify the file and
      authorization suites pass.
- [x] 5.3 Verify the single-file read, the image content route and `_links.cover` follow the gate; add the missing
      assertions to the system file and cover suites.

## 6. Integration and gates

- [x] 6.1 Run `cargo test` and verify every unit and integration test passes.
- [x] 6.2 Run `cargo clippy --all-targets --all-features -- -D warnings` and
      `cargo clippy --all-targets -- -D warnings`; verify both pass.
- [x] 6.3 Run `cargo fmt --all -- --check`; verify it passes.
- [x] 6.4 Run the coverage gate from `AGENTS.md`; verify functions, regions and lines are at least 80%.
- [x] 6.5 Run `script/rule_enforcer.sh check`; verify every rule passes.
- [x] 6.6 Run `script/system.sh` (or `NO_BUILD=1`) and verify the file, authorization, gallery, cover-art and music
      suites pass.
- [x] 6.7 Run `script/investigation.sh` and verify the report includes every new scenario and no orphan annotation.

## Workflow follow-up

- Review the change, then start the apply workflow explicitly with `/opsx-apply`.
- After implementation, the follow-on changes are `replace-infer-with-domain-detector` and `store-provider-artwork`.

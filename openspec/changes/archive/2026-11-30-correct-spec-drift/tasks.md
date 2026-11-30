# Tasks

## 1. Shared fixtures

- [x] 1.1 Obtain the developer's explicit approval for a new shared system-test helper (`TEST-045`), then add album,
      series-tree and cover-attachment creation to `test/system/conftest.py`; verify `ruff` passes and one existing case
      in `test/system/music.py` and one in `test/system/authorization.py` still pass through the helper.
- [x] 1.2 Add a `remove(relative)` helper beside `Sut.write` in `test/util/harness.py` if a case cannot delete through
      `pathlib`; verify no system module imports another feature module (`TEST-063`) and `ruff` passes.

## 2. Documentation corrections

- [x] 2.1 Add the four creation surfaces (`GALLERY_COLLECTION` and `PLAYLIST_COLLECTION` under `LIBRARY`,
      `UPLOAD_COLLECTION` and `USER_COLLECTION` under `INSTANCE`) to the PlantUML tree in `docs/Permissions.md`; verify
      every kind in `chk_resource_kind` appears as a node and the file passes `markdownlint-cli2`.
- [x] 2.2 Replace the six dead paths and the three `library.read`/`library.manage` names in
      `docs/development/Overview.md` with `action.rs`, `grant.rs`, `resource.rs`, `application/authorization.rs`,
      `get_movie_identify*` and the current actions; verify every backticked `src/…` path in the file exists and no
      `library.read|library.manage` remains.
- [x] 2.3 Rewrite the README's "First-Time Admin" section to the one-time setup token and its optional email, matching
      `UC-003`; verify no "generated default password" remains and the file passes `markdownlint-cli2` and `prettier`.
- [x] 2.4 Replace "the five scopes" in `AGENTS.md` with the resource-and-grant model the guide describes; verify the
      paragraph names no removed concept and the file passes `markdownlint-cli2`.

## 3. API-suite surface-wide checkers

- [x] 3.1 Add `resource_address_check` to `test/api/checks.py` and its wrapper to `test/api/hooks.py`, asserting that a
      `200` from `/permission/resource/{kind}/{id}` echoes the requested kind and identifier in `address`; verify
      `script/api_fuzz.sh` completes with no failure on the pinned operations.
- [x] 3.2 Add `stored_kind_check` to `test/api/hooks.py`, deriving the same request with `{kind}` replaced by another
      declared kind and expecting `404`; pin the probes in `schemathesis.toml` where a generated kind cannot reach a
      seeded row; verify `script/api_fuzz.sh` completes with no failure.
- [x] 3.3 Declare `SCN-AUTHORIZATION-001-A` and `SCN-AUTHORIZATION-001-B` in `test/api/scenarios.toml` under their
      checkers; verify each comment's `# <checker name>` matches a name in `hooks.py`, as the file's header requires.

## 4. Resource tree, ownership and the holder rule (system)

- [x] 4.1 Add `test_the_resource_tree_edges_are_what_the_spec_draws` to `test/system/authorization.py`, building
      series→season→episode and album→medium→recording and asserting each leaf's `auth_path` through the permission
      summary; declare `SCN-AUTHORIZATION-002-A/B/C`; verify the case passes.
- [x] 4.2 Add `test_the_holder_rule_holds_for_every_asset_kind`, adopting an image into a gallery item, a video into a
      film, a video into an episode and an audio into a recording, admitting each asset, then asserting `auth_path` and
      `owner_id`; declare `SCN-AUTHORIZATION-041-A`, `SCN-AUTHORIZATION-042-A` and `SCN-GALLERY-012-D`; verify it
      passes.
- [x] 4.3 Add `test_a_catalogue_cover_belongs_to_the_root_admin`, attaching an uploader's image as an album cover and
      asserting the Root Admin owns the image and its file; declare `SCN-AUTHORIZATION-041-B` and
      `SCN-AUTHORIZATION-041-D`; verify it passes.
- [x] 4.4 Add `test_a_second_holder_is_refused`, adopting one orphan into two galleries and asserting `409` with the
      first holder unchanged; declare `SCN-AUTHORIZATION-042-B`; verify it passes.

## 5. Account administration (system)

- [x] 5.1 Add `test_the_account_collection_needs_its_gate` to `test/system/user.py`, listing as a Standard User with no
      grant and asserting `403` with no account, then as an Admin and asserting every account; declare `SCN-USER-010-F`;
      verify it passes.
- [x] 5.2 Add `test_another_account_is_administration`, reading another account by identifier as a Standard User with no
      grant and asserting `403` rather than `404`; declare `SCN-USER-023-B` and `SCN-AUTHORIZATION-038-C`; verify it
      passes.

## 6. Gallery adoption refusals (system)

- [x] 6.1 Add `test_library_artwork_is_not_gallery_media` to `test/system/gallery.py`, attaching an image as a catalogue
      cover and then adding it to a gallery; declare `SCN-GALLERY-007-G` and assert `409` with no item; verify it
      passes.
- [x] 6.2 Add `test_another_callers_orphan_is_not_adoptable`, uploading as one caller and adding as another; declare
      `SCN-GALLERY-007-H` and assert `422` with no item; verify it passes.

## 7. Playlist prune and compaction (system)

- [x] 7.1 Add `test_a_removed_track_compacts_the_stored_indices` to `test/system/music.py`, deleting a middle track and
      asserting the remaining `id` values are the contiguous indices from zero; declare `SCN-MUSIC-023-C`; verify it
      passes.
- [x] 7.2 Add the prune cases — a revoked share, a `Deny` and a visibility change each remove the occurrence, advance
      the last-modified time and leave the indices contiguous; declare `SCN-MUSIC-033-A`, `-B` and `-C`; verify each
      passes.
- [x] 7.3 Add the role-change and move cases — a role change between `Admin` and `Standard` keeps a public recording,
      while a move into a private holder removes the occurrence; mark the exact-collection cases
      `own_instance(reason="exact_collection")`; declare `SCN-MUSIC-033-D` and `SCN-MUSIC-033-E`; verify each passes.
- [x] 7.4 Add the two negative triggers — the recording stays readable through an `AlbumMember`, and another owner's
      playlist is untouched by a deny on the first owner; declare `SCN-MUSIC-033-G` and `SCN-MUSIC-033-H`; verify each
      passes.

## 8. Media removal and observation (system)

- [x] 8.1 Add `test_a_file_with_no_buildable_media_row_is_not_registered` under
      `own_instance(reason="global_filesystem")`, writing a file the sniffer accepts and ffprobe rejects, then asserting
      no file row exists; declare `SCN-MEDIA-INGEST-005-D` and `SCN-MEDIA-INGEST-006-D`; verify it passes.
- [x] 8.2 Add `test_an_in_place_modification_is_not_reregistered`, writing a registered file, overwriting its bytes,
      waiting for the observer and asserting the identifier, path and size are unchanged; declare
      `SCN-MEDIA-INGEST-013-C`; verify it passes.
- [x] 8.3 Add `test_a_removed_cover_leaves_the_album_without_artwork`, removing a cover's file from the root and
      asserting the album survives with no cover; declare `SCN-MEDIA-INGEST-016-A`; verify it passes.
- [x] 8.4 Add the two video removals — a film's video and a gallery item's video — asserting each dependent row is gone;
      declare `SCN-MEDIA-INGEST-016-B`; verify both pass.
- [x] 8.5 Add `test_a_removed_audio_removes_its_recording_and_placements`, removing the audio file and asserting the
      recording and every track placement are gone; declare `SCN-MEDIA-INGEST-016-C`; verify it passes.

## 9. Content streaming (system)

- [x] 9.1 Add `test_content_is_served_byte_for_byte` to `test/system/download.py`, reading a file larger than one chunk
      whole and as a range and comparing it with the stored bytes; declare `SCN-DOWNLOAD-004-A`; verify it passes.

## 10. Denial record vocabulary (system)

- [x] 10.1 Add `test_a_denial_names_the_action_and_the_resource` to `test/system/logging_events.py` under
      `own_instance(reason="log_sink")`, forcing a denial and asserting the record's `action` is a catalog wire name and
      its `target` is `<RESOURCE_KIND>:<id>`; declare `SCN-LOGGING-010-C`; verify it passes.

## 11. Application proofs

- [x] 11.1 Add the storage-failure proof to `src/lib/application/authorization.rs` with a repository that returns an
      error, asserting the decision denies with concealment and records one denial; add the single-read proof with a
      `times(1)` expectation; declare `SCN-AUTHORIZATION-036-A` and `SCN-AUTHORIZATION-036-B`; verify
      `cargo test application::authorization` passes.
- [x] 11.2 Add the failed-prune rollback proof, returning an error from the playlist write after the grant change and
      asserting neither is stored; declare `SCN-MUSIC-033-F`; verify `cargo test` for that module passes.
- [x] 11.3 Add the read-time filter proofs — a playlist holding a recording the caller may not read omits it from the
      track list and answers `404` by index; declare `SCN-MUSIC-021-D` and `SCN-MUSIC-022-C`; verify those tests pass.
- [x] 11.4 Add the atomic-apply proof, failing the second write of an apply and asserting no field of the entry changed;
      declare `SCN-METADATA-ENRICHMENT-024-F`; verify the test passes.
- [x] 11.5 Add the music candidate-order proof through `IdentifyMusic` with a mock provider, asserting the provider's
      order is preserved; declare `SCN-METADATA-ENRICHMENT-023-A`; verify the test passes.
- [x] 11.6 Add the ingester's failed-removal proof, returning an error from the delete and asserting the record is
      retained and the file reported missing while the scan continues; declare `SCN-MEDIA-INGEST-015-B`; verify the test
      passes.
- [x] 11.7 Add the file-listing proof, asserting a `SCANNED` file whose holder the caller may not read is absent from
      the collection exactly as any other file; declare `SCN-FILE-004-E`; verify the test passes.
- [x] 11.8 Annotate the existing non-finite measurement tests with the criteria they prove; declare `SCN-AUDIO-002-D`
      and `SCN-VIDEO-002-D`; verify both annotations sit above a test that fails when the domain check is removed.

## 12. Adapter proofs

- [x] 12.1 Add the provider-mapping and artwork proofs with stubbed responses — a candidate with no artist or year, a
      release candidate carrying its album, a medium's format and track count, and artwork returned as image content;
      declare `SCN-METADATA-ENRICHMENT-002-C`, `-002-D`, `-004-D` and `-005-A`; verify those tests pass.
- [x] 12.2 Add the failover proofs — every provider fails, a failure asks the provider once, and an invalid request does
      not fail over; declare `SCN-METADATA-ENRICHMENT-013-D`, `-013-E` and `-013-F`; verify those tests pass.
- [x] 12.3 Add the ingest completion proof at the application layer, seeding a file row with no audio row and asserting
      the scan probes it and records the audio row as completed; declare `SCN-MEDIA-INGEST-010-A`; verify the test
      passes.

## 13. Repository walk proofs

- [x] 13.1 Add a repository test that seeds a 33-edge chain and asserts the decision stops at the 32nd edge and denies
      when the only grant is on the instance root; declare `SCN-AUTHORIZATION-004-B`; verify `cargo test` on the
      resource repository passes.
- [x] 13.2 Add a repository test that seeds a cyclic chain and asserts the walk terminates after one visit per resource;
      declare `SCN-AUTHORIZATION-004-C`; verify the test passes and the suite does not hang.

## 14. Domain proofs

- [x] 14.1 Add the four name-interpretation cases with the exact names from the criteria — a folder year, a series
      episode, absolute numbering and a season from the folder — asserting the first query's kind, title, season and
      episode; declare `SCN-METADATA-ENRICHMENT-009-A`, `-009-B`, `-010-A` and `-010-B`; verify
      `cargo test media_name_interpreter` passes.
- [x] 14.2 Add the release-query proof, asserting a release query searches one edition rather than the album; declare
      `SCN-METADATA-ENRICHMENT-018-B`; verify the test passes.

## 15. Integration checks

- [x] 15.1 Run `cargo test`, both clippy configurations, `cargo fmt --all -- --check` and
      `script/rule_enforcer.sh check`; verify every command exits zero.
- [x] 15.2 Run `script/system.sh`; verify the whole system suite passes, including every case added above.
- [x] 15.3 Run `script/api_fuzz.sh`; verify it passes with both new checkers registered.

## 16. Production: the resource tree and the holder rule

- [x] 16.1 Add `episode_id` to the series port and its SQLite adapter; make `put_series_episode` create the `EPISODE`
      resource under the season and adopt the episode's video and backing file into it; verify the application and
      repository tests pass.
- [x] 16.2 Add `medium_id` to the music port and its SQLite adapter; make `put_album_medium` create the `MUSIC_MEDIUM`
      resource under the album; verify the application and repository tests pass.
- [x] 16.3 Make `put_album_track` create or move the `MUSIC_RECORDING` resource under its medium and adopt the
      recording's audio and backing file into it; verify the application tests pass.
- [x] 16.4 Make `create_movie` adopt the film's video and backing file into the `MOVIE` resource; verify the application
      tests pass.
- [x] 16.5 Make `remove_playlist_track` compact the surviving indices after a removal and add the application test;
      verify the test passes.

## Workflow follow-up

- Never add `devenv test` as a task in an applied change: the traceability check reads `openspec/specs/` and cannot see
  the change's deltas until they are archived. Run the individual gates during apply and leave the combined gate to the
  archive phase.

- Archive `correct-spec-drift` once the review requirements are satisfied, so the deltas land in `openspec/specs/`.
- Regenerate `docs/development/artifacts/RequirementsTraceabilityCoverage.html` with `script/investigation.sh` after
  archiving (it reads the main specs, not the deltas) and verify no scenario the change proved still reports
  `data-status="gap"`, and that the only remaining gaps are the ones this change deliberately leaves (none expected).
- Verify the archived change and the regenerated artefact in one final review.

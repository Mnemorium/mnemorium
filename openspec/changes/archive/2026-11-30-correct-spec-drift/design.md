# Design

## Context

See `proposal.md` — Why. Two facts shape everything below.

The **engine** is the resource-and-grant one: `Action` has 13 wire values, `ResourceKind` has 24, and the decision is
`root OR owner OR holder OR grant OR visibility` over the authorization-parent chain. The **specification**, the module
map and the permissions guide were written around the earlier scope model, and the traceability artefact reports 54
scenarios with no declared proof.

The **proof surface** has three seams: the container system suite (HTTP only, `own_instance(reason=…)` for anything
global), the Schemathesis run over the seeded fixture (root identity, pinned operation ids, derived probe requests), and
Rust tests at their own seam. `GET /permission/resource/{kind}/{id}` returns `owner_id` and `visibility`, and
`GET /permission/summary?…&action=…` returns `auth_path` — the stored chain `[self, parent, …, INSTANCE]`. That makes
the resource tree, ownership and the holder rule black-box observable; nothing else about the engine is.

## Goals / Non-Goals

**Goals:**

- Every changed requirement states exactly what the code enforces, and nothing it does not.
- Every one of the 54 unproven scenarios carries a proof at the lowest layer that can observe it, black-box wherever a
  client can reach the behaviour.
- A surface-wide rule is proved once, over the surface, instead of by one endpoint standing in for the system.

**Non-Goals:**

- Implementing assignment-time cycle or depth rejection (`REQ-AUTHORIZATION-004`), which no request can reach.
- Adding a provider seam to the container so metadata-enrichment traffic becomes black-box; that is a separate change.
- Making the 32-edge and cycle checks reachable through the API; the tree is six deep by construction.
- Adding any production behaviour beyond the resource and holder writes the existing requirements already state.

## Decisions

### D1 — An account surface is administration, and administration answers `403`

`GET /user` decides `Discover` on `USER_COLLECTION` and then returns **every** account; `GET|PATCH|DELETE /user/{id}`
decides on the account's `User` resource and maps any denial to `403`. The spec states that, with the rule in
`REQ-AUTHORIZATION-038` and the surface in `REQ-USER-010`/`023`.

Alternatives rejected:

- **Filter the account listing per item**, as the gallery listing does. It would answer `200 []` to a Standard User,
  which reads as "no accounts exist" and hides an administration denial behind an empty collection; the code's `403` is
  the clearer contract and is what the product wants.
- **Conceal another account as `404`** per the general read rule. That contradicts `REQ-USER-023-B` and the handler's
  deliberate `NotAdmin` mapping, and it would make an administration refusal indistinguishable from a typo.

### D2 — `REQ-AUTHORIZATION-004` states the walk, not an assignment refusal

`create`, `reassign_owner` and `save` store any parent; `ancestors` stops at 32 edges and visits each resource once. The
requirement is reworded to that guarantee and the two scenarios are restated so a repository test can seed a 33-edge
chain and a cycle and observe the decision.

Alternatives rejected:

- **Implement the refusal.** Nothing in the API names an authorization parent, so the branch would be unreachable
  defensive code with no black-box proof and no caller able to trigger it. The walk already terminates, so the security
  property (a decision never loops or over-reads) holds without it.
- **Delete the requirement.** The bound is real and worth stating; only its assignment clause is fiction.

### D3 — The one-time migration stops being a requirement

`REQ-AUTHORIZATION-037` describes a table rebuild that shipped in 0.39.0. It is removed; the invariant that every
authorizable entity is a `Resource` stays in `REQ-AUTHORIZATION-001`. This also removes two scenarios from the gap list
that no test could honestly prove.

### D4 — One system case may declare several scenarios when they assert one rule

The holder rule is one assertion across five places, so one case adopts an image into a gallery item, a video into a
film, a video into an episode and an audio into a recording, then asserts each `auth_path` and `owner_id`, and declares
`SCN-AUTHORIZATION-041-A`, `SCN-AUTHORIZATION-042-A` and `SCN-GALLERY-012-D`. The same shape covers the tree edges
(`002-A/B/C`) in one case. This is the opposite of the rejected alternative: a case per endpoint that would re-assert
the same engine rule five times and still prove nothing about the other four.

Alternatives rejected:

- **A case per endpoint.** It multiplies fixtures, hides that one rule is under test, and invites the false
  generalization the proposal exists to remove.

### D5 — The two surface-wide rules become API-suite checkers

`SCN-AUTHORIZATION-001-A` (the decision uses stored facts) and `-001-B` (a client claim is ignored) apply to every
resource-addressing operation, not to one endpoint. Both are added to `test/api/` as checks over the operations the
fixture pins:

```
resource_address_check   a 200 from /permission/resource/{kind}/{id}
                         echoes the requested kind and identifier in `address`
stored_kind_check        the same request with `{kind}` swapped for another
                         declared kind answers 404, never a body for another row
```

Both run once per operation and are declared in `test/api/scenarios.toml`, so the traceability matrix records them as
API evidence. Alternatives rejected: a system case per kind (proves the parser, not the rule) and a Rust test (proves
the engine, not that every route passes the stored kind).

### D6 — Proof placement is black-box first, then the lowest observing layer

| Behaviour                                                                                                   | Layer                                      | Why not higher                                 |
| ----------------------------------------------------------------------------------------------------------- | ------------------------------------------ | ---------------------------------------------- |
| tree edges, holder and ownership, adoption refusal, playlist prune, index compaction, media removal cascade | system                                     | the only place a client can create the state   |
| a probe that cannot build a media row, an in-place modification, an unrepresentable measurement             | system (`own_instance(global_filesystem)`) | needs a writable library root and the observer |
| a failed commit or a failed prune, a storage error, a chain read once                                       | application                                | needs an injected failure                      |
| provider mapping, failover, artwork download, music identification                                          | wiremock / application                     | the container has no provider seam             |
| name-to-query interpretation, music query shape                                                             | domain service / unit                      | the query is only visible to the provider      |
| a 33-edge chain, a cycle                                                                                    | repository                                 | the API cannot build either                    |

### D7 — Unrepresentable measurements are stated where they are enforced

The domain (`Audio::try_new`, `Video::try_new`) and the DDL `CHECK`s reject a non-finite or negative value, and the
probe reports such content as unsupported, so ingest skips it. `REQ-AUDIO-002` and `REQ-VIDEO-002` state the constraint
and `REQ-MEDIA-INGEST-005` states the skip. No production change.

### D8 — `REQ-DOWNLOAD-004` is split by what can be observed

Byte identity and the range stay black-box (`004-A`); the bounded read is stated separately (`004-C`) so an adapter test
with a small buffer observes it. The requirement keeps one statement of both clauses.

### D10 — The tree and holder writes are completed where the requirements already place them

`REQ-AUTHORIZATION-002` and `REQ-AUTHORIZATION-041` are not new rules, but three writes never stored what they state. A
created episode, medium and recording store no resource, so a permission summary cannot walk them; a film, episode and
recording never adopt their video or audio, so the asset's authorization parent stays unset and only its uploader can
read it. The fix stays at the write that creates the edge:

- `create_movie` adopts the film's video and its backing file.
- `put_series_episode` creates the `EPISODE` resource under the season and adopts the episode's video and file.
- `put_album_medium` creates the `MUSIC_MEDIUM` resource under the album.
- `put_album_track` creates or moves the `MUSIC_RECORDING` resource under its medium and adopts the recording's audio
  and file.

Two repository reads make the resource addressable: `episode_id` on the series port and `medium_id` on the music port.
Every adoption uses `ResourceRepository::reassign_owner`, so the one-holder trigger (`REQ-AUTHORIZATION-042`) still
refuses a second holder. The admin-grant write (`REQ-AUTHORIZATION-043`) is already in place.

Alternatives rejected:

- **Prove only the seeded trees.** The seeded rows already carry these edges, so a test over them proves the seed, not
  the write a client performs; it would leave the three writes silently inconsistent with the specification.
- **Expose the resource identifier on the episode and medium.** The task only needs the asset's `auth_path`, which
  already names the episode and medium, so no wire change is required.

### D11 — A role grant stops at a private boundary

The seeded `STANDARD` role holds `VIEWER` on the catalogue, and `VIEWER` includes `ViewMetadata`. Because a grant
inherits through the authorization-parent chain, that role reached every catalogue recording whatever its own album's
visibility: a private album was still readable, so a playlist never pruned the recording it held. The engine now stops a
role grant at a `PRIVATE` resource on the chain from the addressed resource up to the grant's own resource. An explicit
user grant is a per-resource share and still applies, so a private gallery shared with a user keeps working. A private
album therefore removes the catalogue role's access to its recordings, and `REQ-MUSIC-033` prunes the occurrence; a role
change between `Admin` and `Standard` still keeps it, because both roles reach a public recording and neither crosses a
private one.

Alternatives rejected:

- **Rewrite the prune requirement to "only a deny removes".** It would make a private album readable by every
  authenticated user, contradicting the plain meaning of `PRIVATE` and the permissions guide.
- **Exclude only recordings from the catalogue grant.** The same contradiction would remain for a private film, show or
  album itself; stopping the role grant at the private boundary states the rule once.

### D12 — A removal compacts the stored indices

`REQ-MUSIC-023` states that removing an occurrence re-indexes the remaining tracks from zero. `RemovePlaylistTrack`
removed the row but left the following indices in place, so a playlist read reported gaps. The use case now sorts the
survivors and calls `MusicPlaylist::apply_order` before saving, in the same transaction that removes the occurrence.

### D9 — The shared system-test helper needs approval

The account, tree and holder cases need album, series, season, episode and recording creation, shared by at least the
authorization and music modules, so the helper belongs in `conftest.py`. `TEST-045` requires the developer's explicit
approval for a new shared helper; the task is written with that gate rather than slipping it into a case.

## Risks / Trade-offs

- **A shared-instance case mutates global state.** Role changes and catalogue grants are global. → Mark the cases that
  assert exact collections `own_instance(reason="exact_collection")`; keep every other case confined to a resource the
  case created.
- **Watcher assertions race the observer.** `TEST-056` caps a deliberate sleep at 3 s. → Use `wait_for_ingest` and
  pre-seeded directories; an in-place modification is asserted by absence after a registered write, not by a fixed wait.
- **`016-B` needs a video that both a film and a gallery item use.** A video backs one or the other. → Two cases: a film
  video and a gallery video, each removed from the root.
- **Seeding a 33-edge chain or a cycle writes rows the API forbids.** → Repository integration tests on an in-memory
  database (`TEST-033`), never the shared container.
- **The two new API checkers may expose fixture drift rather than rule drift.** → Budget for fixing a
  `schemathesis.toml` pin or a seed row when a checker first fails; the check asserts the rule, so a fixture that names
  a wrong kind is the defect to fix.
- **The traceability artefact moves 54 rows at once.** → Regenerate with `script/investigation.sh` and review the diff;
  never hand-edit the JSON sidecar (`TEST-054`).
- **Four requirement scenarios change wording while keeping their identifiers.** → The archive-time validator matches
  scenarios by title, so each keeps its original title; only the steps change.

## Migration Plan

No data or wire migration. The specification deltas archive into `openspec/specs/`; the docs and the README take the
correction in the same change; `script/investigation.sh` regenerates the artefact. Rollback is a normal revert of the
change: no runtime state is touched.

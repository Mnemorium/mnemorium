# Proposal

## Why

The 0.39.0 resource-and-grant rewrite replaced the permission scope model, and the specification set has not finished
following it. One requirement still publishes the deleted scope vocabulary as the values a denial record carries; one
guarantee it states is not implemented; the administration behaviour of an account is left implicit; and the resource
tree the authorization specification calls canonical is four kinds short. The traceability artefact also reports 54 of
968 scenarios with no declared proof, concentrated in authorization, music and metadata enrichment.

An operator or client reading the specification today mis-parses every `authz_failed` record, cannot derive the account
administration rules, and cannot tell which behaviours are merely unproven from which are untrue. Proving the resource
tree and the holder rule also exposed that the server only stores them for some writes: a created film, episode or
recording does not yet hold its asset, and a created episode, medium or recording does not yet store a resource. The
seeded catalogue role grant also crossed a private album, so a private album stayed readable and its playlist
occurrences were never pruned.

## What Changes

- **Denial records publish the live vocabulary.** The `authz_failed` action set becomes the fixed action catalog and the
  target becomes `<RESOURCE_KIND>:<id>`.
- **An account read is administration.** The user specification states that the collection is gated on `USER_COLLECTION`
  and returns every account, that another account's read is decided on its `User` resource, and that either denial
  answers `403`; the authorization specification names administration as the case where a read does not conceal. The
  duplicate own-account requirement is removed.
- **Role grants are seeded at creation too.** Account creation stores the `ADMIN` `Owner` grant on the new `User`
  resource; a new requirement states that invariant so it is not migration-only.
- **The depth guarantee states what is enforced.** Assignment does not reject a cycle or an over-deep parent; the
  decision stops at 32 edges and terminates on a cycle. The requirement is reworded to that guarantee and its two
  scenarios are rewritten to the walk.
- **A migration stops being a requirement.** The one-time table rebuild is deleted, and its surviving invariant — every
  entity resolves to a resource — is stated in the resource requirement that already owns it.
- **The resource tree and the holder rule are stored by every write that creates them.** A created episode, medium and
  recording store their resource, parented to their season, album and medium; a film, episode and recording adopt their
  video or audio and its backing file once, owned by the scope owner.
- **An unrepresentable measurement is refused.** Audio and video measurements are non-negative and finite, and a file
  whose content reports one the server cannot represent is skipped by ingest instead of being stored.
- **Content streaming is split into what each layer can observe.** Byte identity stays a black-box statement; the
  bounded-memory clause becomes a statement an adapter test observes.
- **A role grant stops at a private resource.** The catalogue role grant no longer makes a private album readable, so
  making a holder private prunes its occurrences; a role change between the two roles keeps them.
- **A removed track compacts the stored indices.** Removing an occurrence re-indexes the survivors from zero instead of
  leaving a gap.
- **Every unproven scenario gains a declared proof, black-box first.** Twenty new system cases prove the behaviours a
  client can reach, two new API-suite checkers prove the two surface-wide rules instead of one endpoint standing in for
  the system, and the remainder are proven at the lowest Rust layer that can observe them. Four scenarios that cannot be
  reached as written are folded into the scenario that already proves the behaviour.
- **Four documents are corrected.** The canonical resource tree gains its creation surfaces; the module map loses six
  dead paths and three dead action names; the README's first-admin flow describes the setup token; and the project
  instructions stop naming the five scopes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `authorization`: the depth guarantee is reworded to the enforced walk; role grants are seeded by account creation with
  a stated `ADMIN` `Owner` grant per `User` resource; administration is named as the exception to read concealment and a
  gated collection as the exception to listing filtering; the migration requirement is removed and its scenario folded
  into the resource requirement; the adoption scenario is folded into the catalogue-cover scenario.
- `user`: the account collection states its administration gate and unfiltered result; another account's read is stated
  as administration answering `403`; the duplicate own-account requirement is removed.
- `logging`: the `authz_failed` action vocabulary becomes the action catalog and the target becomes the addressed
  resource kind and identifier.
- `audio`: a measurement is non-negative and finite.
- `video`: a measurement is non-negative and finite, alongside the existing sign rules.
- `media-ingest`: content reporting a measurement the server cannot represent is skipped, and nothing is registered.
- `download`: byte identity and the bounded-memory clause are stated separately so each is observed at its own layer.
- `file`: the listing rule names a `SCANNED` file rather than an `ENRICHED` one, which the origin vocabulary does not
  contain.
- `music`: the playlist prune states the enforced rule. A role grant stops at a private resource, so a private album, a
  revoked share, a deny or a move to a private holder removes the occurrence; a role change between `Admin` and
  `Standard` keeps it.

## Impact

- `openspec/specs/{authorization,user,logging,audio,video,media-ingest,download}/spec.md` (delta), then the main specs
  on archive.
- `test/system/{authorization,music,gallery,media_ingest,download,user,logging_events}.py`: the new black-box cases and
  the scenarios they declare.
- `test/api/{hooks.py,scenarios.toml}`: `resource_address_check` and `stored_kind_check`.
- `src/lib/application/authorization.rs`, `.../use_case/{ingest_media,add_playlist_track,delete_user,apply_*}.rs`,
  `src/lib/domain/service/media_name_interpreter.rs`, `src/lib/infrastructure/outbound/{reqwest,metadata,sqlx}/*` and
  `src/lib/domain/model/{audio,video}.rs`: the proofs at their lowest layer.
- `src/lib/application/use_case/{create_movie,put_series_episode,put_album_medium,put_album_track}.rs`, the series and
  music repository ports and their SQLite adapters: the resource and holder writes the existing requirements already
  state, the one production change this correction needs.
- `docs/Permissions.md`, `docs/development/Overview.md`, `README.md`, `AGENTS.md`.
- `docs/development/artifacts/RequirementsTraceabilityCoverage.html`: regenerated by `script/investigation.sh`.

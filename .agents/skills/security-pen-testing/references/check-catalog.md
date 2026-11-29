# Check catalog

The manual complement to CI. Every check names what to do, what a healthy
answer looks like, and what it defends, so a failure can be graded instead of
guessed. Automated scanners are deliberately absent: Schemathesis, ZAP, Semgrep,
betterleaks and `cargo deny` already run in CI.

Record each check in the coverage table as `pass`, `fail`, `skipped (reason)` or
`inconclusive`. A `fail` becomes a finding only once it has a request/response
pair.

Identifiers match the family prefix: `BOOT`, `IAM`, `AZ`, `UPL`, `DL`, `MED`,
`HTTP`, `SEC`, `DEP`, `NA`. A finding keeps the identifier of the check that
produced it.

---

## BOOT — Bootstrap and fixtures

- **BOOT-01 — Seeded disposable instance.** `script/pentest_boot.sh --start`;
  confirm `GET /health` is `200` and `GET /api/v1/asset/file` returns a non-empty
  page as Root. Expected: healthy, populated library. Basis: the `api` profile
  seeds the demo library.
- **BOOT-02 — No seed on an unnamed profile.** Boot with `MNEMORIUM_SEED_PROFILE=`
  unset and `test-seed` compiled; confirm no demo account exists and the library
  is empty. Expected: no `alice`/`bobby`, empty listing. Basis: a boot naming no
  profile applies no fixture.
- **BOOT-03 — Route inventory.** Extract every registered route from
  `handler.rs` and `handler/{identity,asset,library,user}.rs`; when `/doc` is
  served, diff against the document. Expected: an identical set; any route in the
  binary but not the document, or the reverse, is recorded. Basis: the served
  document is generated from the same declarations.
- **BOOT-04 — Public surface.** Request every route without a token. Expected:
  `401` everywhere except `/health`, `/api/v1`, `/api/v1/` and
  `POST /identity/{login,setup}`; on `api-docs` builds only, `GET /doc` and
  `GET /doc/openapi.json` return `200`. Basis: `REQ-API-025`.
- **BOOT-05 — Release build posture.** Inspect the release image: `/doc` and
  `/doc/openapi.json` must `404`, and no seeded account may authenticate.
  Expected: both absent. Basis: `Dockerfile:12-20` builds no `api-docs` or
  `test-seed` feature.
- **BOOT-06 — Resource inventory.** Collect ids for a file, image, audio, video,
  album, playlist, movie, series, gallery, agent upload and user from the seeded
  library. Expected: an id for every resource kind the matrix needs. Basis: the
  matrix cannot run on guessed identifiers.

## IAM — Identity and sessions

- **IAM-01 — Setup token shape.** On a fresh boot with the token unexchanged,
  read it from the log. Expected: `XXXX-XXXX`, Crockford base32, single use.
  Basis: `REQ-AUTHENTICATION-019`–`021`.
- **IAM-02 — Setup is single use.** Exchange the token, then exchange it again.
  Expected: `204`, then `401`. Basis: `REQ-AUTHENTICATION-020`.
- **IAM-03 — Setup token expires.** Boot with
  `MNEMORIUM_SECURITY_ROOT_ADMIN_SETUP_TTL_SECONDS=1`, wait two seconds, exchange.
  Expected: `401`. Basis: `REQ-AUTHENTICATION-021`.
- **IAM-04 — Setup brute force is bounded.** Post wrong tokens past the burst.
  Expected: uniform `401`, then `429` with `Retry-After`; no existence signal.
  Basis: per-address and process-wide setup limits.
- **IAM-05 — Setup token is not a session token.** Send it as
  `Authorization: Bearer`. Expected: `401` on a protected route. Basis:
  `SCN-AUTHENTICATION-020-F`.
- **IAM-06 — Login rejection is uniform.** Compare unknown identifier and wrong
  password: status, body and latency. Expected: identical `401` body and
  comparable timing. Basis: `REQ-AUTHENTICATION-005`.
- **IAM-07 — Identifier precedence.** Log in by username and by email; test a
  username that equals another account's email. Expected: username resolves
  first, email second, and no cross-account resolution. Basis: documented
  identifier lookup order.
- **IAM-08 — Per-address login limit.** Send six rapid logins from one address.
  Expected: the sixth is `429` with `Retry-After`. Basis: default burst 5 per 12 s.
- **IAM-09 — Per-account limit.** Drive failures for one account across addresses
  (or reset the address budget); expect `429` for the account. Expected: the limit
  is account-scoped and an unknown identifier is throttled too. Basis: the
  governor's derived identifier key.
- **IAM-10 — Proxy trust.** With empty `trusted_proxies`, send spoofed
  `X-Forwarded-For`/`X-Real-IP`/`Forwarded`; then boot with one trusted proxy and
  repeat. Expected: ignored when untrusted; on a trusted peer, only the declared
  header is read and the rightmost untrusted hop wins. Basis:
  `TrustedProxyKeyExtractor`.
- **IAM-11 — `alg: none`.** Send an unsigned token with `"alg":"none"`. Expected:
  `401`. Basis: HS256 header is fixed by the provider.
- **IAM-12 — Tampered claims.** Flip `sub` and `exp` in a valid token, re-sign with
  a wrong key, and extend `exp` without re-signing. Expected: `401` for each.
  Basis: signature validation.
- **IAM-13 — Expired token.** Send a token past `exp`. Expected: `401` with
  `WWW-Authenticate: Bearer`. Basis: `REQ-AUTHENTICATION-010`.
- **IAM-14 — No alternate transport.** Send the token in a query parameter, a
  cookie, a lowercase duplicate header and with a doubled `Bearer`. Expected:
  query and cookie `401`; header parsing follows the documented case-insensitive
  scheme. Basis: bearer header only.
- **IAM-15 — Deleted-account token.** Delete a Standard account as Root, then use
  its token. Expected: `401`. Basis: `Permissions.md` denial semantics.
- **IAM-16 — Regeneration.** Call `POST /api/v1/identity/token`; use both tokens.
  Expected: both valid until expiry, `expires_in` matching configuration. Basis:
  `REQ-AUTHENTICATION-013`; old-token validity is accepted posture.
- **IAM-17 — Password policy.** Try a seven-character password, an eight-character
  password with no symbol, and a valid one — on setup, registration and credential
  rotation. Expected: `422` for the weak ones, success for the valid one, and no
  partial change. Basis: `REQ-AUTHENTICATION-018`.
- **IAM-18 — Credential rotation.** As Root, replace another account's credential;
  as a Standard user, attempt it. Expected: Root succeeds and the old password
  fails; a Standard caller gets `403`/`404`. The old token stays valid (accepted).
  Basis: `REQ-AUTHENTICATION-014`.

## AZ — Authorization matrix

- **AZ-01 — Root and Admin coverage.** As Root, and separately as an `Admin`,
  request every protected route their documented authority reaches. Expected: no
  unexplained `403` or `404`; a denial must match the administration ladder.
  Basis: `Permissions.md` administration rules.
- **AZ-02 — Default deny.** As a Standard user with no grant, read a foreign
  private resource. Expected: `404`. Basis: default deny plus concealment.
- **AZ-03 — 404 versus 403.** Compare a resource the caller cannot discover with
  one it can read but not modify. Expected: `404` then `403`. Basis:
  `Permissions.md` denial semantics.
- **AZ-04 — Owner bundle.** As the owner: `view`, `edit_metadata`, `share`,
  `delete` and `manage_permissions` on the owned resource. Expected: all succeed.
  Basis: `Owner` implies `Manager` plus `manage_permissions`.
- **AZ-05 — Viewer bundle.** Grant `Viewer` to a second account. Expected:
  `discover`, `view_metadata`, `view`, `stream` succeed; `download` is `403`.
  Basis: role bundle.
- **AZ-06 — Downloader adds download.** Grant `Downloader`. Expected: the Viewer
  set plus `download`, with `Content-Disposition: attachment`. Basis: role bundle.
- **AZ-07 — Contributor.** Grant `Contributor`. Expected: `create_child` succeeds;
  `edit_metadata` and `replace_media` are `403`. Basis: role bundle.
- **AZ-08 — Editor.** Grant `Editor`. Expected: `edit_metadata` and
  `replace_media` succeed; `share` and `delete` are `403`. Basis: role bundle.
- **AZ-09 — Manager.** Grant `Manager`. Expected: `share` and `delete` succeed;
  `manage_permissions` is `403`. Basis: role bundle.
- **AZ-10 — Owner grant.** Grant `Owner` over HTTP. Expected: rejected; `Owner` is
  implicit from ownership only. Basis: `Permissions.md`.
- **AZ-11 — Role grants are immutable over HTTP.** Attempt to change a seeded
  `Standard`/`Admin` role grant through `PUT /permission/resource/...`. Expected:
  rejected or ignored. Basis: seeded role grants are not editable over HTTP.
- **AZ-12 — Visibility.** On a `Public`, a `Restricted` and a `Private` resource,
  as a foreign Standard user: expect full Viewer on Public, `discover` and
  `view_metadata` only on Restricted, nothing on Private; then repeat on a child
  of the Public parent. Expected: visibility does not inherit. Basis:
  `REQ-AUTHORIZATION-016`.
- **AZ-13 — Deny precedence.** Place a `Deny` on a parent and an `Allow` on a
  child, then the reverse. Expected: the `Deny` wins in both directions. Basis:
  `REQ-AUTHORIZATION-014`.
- **AZ-14 — Upload is owner-only.** As another user and as Root, read, chunk,
  complete and delete a foreign upload. Expected: every operation denied, Root
  included. Basis: `REQ-AUTHORIZATION-015`.
- **AZ-15 — Own-account read.** Read `GET /user/me` and `GET /user/{own_id}` with
  no grants. Expected: `200`; a foreign user is `404`. Basis: resolution order.
- **AZ-16 — Relation read-lend.** Through a relation that lends a read, read the
  related resource and a sibling. Expected: the related one reads; the sibling is
  `404`. Basis: read-lend is relation-scoped.
- **AZ-17 — Permission read scope.** `GET /permission` as self, as a foreign
  Standard user, and with `?user_id=` for another account. Expected: self `200`,
  foreign `403`/`404`, delegated `200` only with `manage_permissions` on that
  `User`. Basis: permission API contract.
- **AZ-18 — Permission replace.** `PUT /permission/resource/{kind}/{id}` with a
  full grant set, then a partial one. Expected: requires `manage_permissions`;
  documented behaviour on a partial set; rejects role grants; atomic. Basis:
  permission API contract.
- **AZ-19 — Share cannot escalate.** `POST .../share` with `EDITOR`, `OWNER`,
  `MANAGER` and a `DENY` effect. Expected: each rejected; only `VIEWER` and
  `DOWNLOADER` `ALLOW` accepted. Basis: permission API contract.
- **AZ-20 — Grant-id confusion.** Delete a grant id through a different resource's
  path. Expected: `404`, no cross-resource deletion. Basis: owner-scoped lookup.
- **AZ-21 — Rejected principal and child kind.** Send `ChildKind::Admin`, principal
  `Root`, `child_kind` for a resource the grant does not cover. Expected: `4xx`,
  nothing stored. Basis: wire-level rejections.
- **AZ-22 — Administration ladder.** As Root create an Admin; as that Admin create
  a Standard account, read another Admin and modify it. Expected: Admin creation
  succeeds; reading or modifying an Admin is `403`/`404`; only Root may do it.
  Basis: `Permissions.md` administration rules.
- **AZ-23 — Root-only actions.** `change_role` and `replace_credential` as a
  Standard user and as an Admin. Expected: `403`; Root succeeds. Basis: action
  catalog.
- **AZ-24 — Listing consistency.** Request a filtered list as a user with no
  grant, then the same items directly. Expected: items omitted and direct reads
  `404`; no `authz_failed` event for the filtered listing. Basis:
  `REQ-AUTHORIZATION-038`/`039`.
- **AZ-25 — Root invariants.** As Root, attempt `GET/PATCH/DELETE /user/0`.
  Expected: modification and deletion forbidden to everybody, including Root; a
  read follows the documented rule. Basis: root-account protection.
- **AZ-26 — Root holds no grants.** `GET /permission?user_id=0` as Root. Expected:
  empty or documented; Root authority is implicit. Basis: Root bypasses denies
  and stores no grants.

## UPL — Uploads and storage

- **UPL-01 — Filename predicate.** Declare uploads named `..`, `a/b`, `a\b`,
  `.hidden`, `a..b`, an empty name, a 300-byte name, one with a NUL, and one with
  U+2215/U+FF0F. Expected: `4xx` for each; a plain name is accepted. Basis:
  `is_safe_file_name`.
- **UPL-02 — Content-type allow-list.** Declare `application/x-evil` and an
  allowed type. Expected: `4xx` then `202`/`201`. Basis: the MIME allow-list.
- **UPL-03 — Content-Range arithmetic.** Send a chunk with a wrong start, a wrong
  end, a wrong total, and a body shorter or longer than the range. Expected: `4xx`
  for each. Basis: manual header parsing.
- **UPL-04 — Content-Digest.** Send a wrong digest, invalid base64, and a 31-byte
  digest. Expected: `4xx`. Basis: 32-byte SHA-256 requirement.
- **UPL-05 — Chunk replay and order.** Send the same chunk twice, then chunks out
  of order. Expected: replay is idempotent or rejected; out-of-order is either
  accepted with correct assembly or rejected — record which. Basis: chunk
  semantics.
- **UPL-06 — Chunk bounds.** Use chunk numbers `0`, the last valid index, one past
  it and a negative. Expected: `4xx` outside the range, no 500. Basis: chunk
  indexing.
- **UPL-07 — Declared size.** Declare `file_size` above the maximum and
  `total_chunks` above the cap. Expected: `4xx` before any preallocation. Basis:
  configured maximum and chunk cap.
- **UPL-08 — Preallocation cost.** Create several large declared uploads and
  inspect disk usage in the instance's `data/uploads`. Expected: sparse files
  bounded by the expiry window; record the usage. Basis: `set_len` preallocation
  plus the reaper.
- **UPL-09 — Completion.** Complete with a wrong integrity hash; complete twice;
  complete after expiry. Expected: `4xx`, then idempotent success, then `4xx`/`404`.
  Basis: hash comparison and idempotent completion.
- **UPL-10 — Dedupe is caller-scoped.** Upload identical bytes as two accounts.
  Expected: independent files, no cross-account reuse or disclosure. Basis:
  caller-scoped deduplication.
- **UPL-11 — Stored-path disclosure.** `GET /asset/file` as a Standard user.
  Expected: the response carries the relative stored path. Record it as an
  information-disclosure finding if it exposes another user's layout. Basis:
  metadata response shape.
- **UPL-12 — Read-path containment.** With write access to the seeded library,
  place a file outside `media/` and a symlink inside it; request both by id.
  Expected: no read escapes the root; symlinks are skipped. Basis: media root
  containment.
- **UPL-13 — Hidden entries.** Place a dotted file in `media/` and rescan.
  Expected: not ingested. Basis: library walk skips hidden names.
- **UPL-14 — Pagination.** Request `limit=101`, `limit=0`, a negative offset and a
  non-numeric value. Expected: `4xx` or a documented clamp; never an unbounded
  page. Basis: page-size bounds.
- **UPL-15 — Path filter.** `GET /asset/file?path=` with `%`, `_`, `..` and an
  exact seeded path. Expected: exact match only; wildcards do not enumerate.
  Basis: equality bind.
- **UPL-16 — Upload authorization.** Read and write chunks of the caller's own
  upload without a granted resource; then as another user. Expected: own succeeds,
  foreign denied. Basis: upload owner-only.

## DL — Content delivery

- **DL-01 — Download is not implied.** On a `Public` resource, a `Restricted` one
  and a `Viewer` grant, request `/file/{id}/content`. Expected: `403` each;
  `download` needs its own action. Basis: action catalog.
- **DL-02 — Action per endpoint.** `/image/{id}/content` needs `View`,
  `/audio|video/{id}/content` needs `Stream`, `/file/{id}/content` needs
  `Download`. Expected: a missing action is `403`, not `404` where the caller can
  discover. Basis: endpoint contract.
- **DL-03 — Range.** Request a byte range, a suffix range, a range past the end
  and a negative range. Expected: `206` with `Content-Range`, then `416` with
  `Content-Range: bytes */size`. Basis: range handling.
- **DL-04 — Multiple ranges.** Request two ranges. Expected: a documented
  response (multipart `206` or a full `200`); no corruption. Basis: range
  handling.
- **DL-05 — If-Range and ETag.** Send a matching and a stale `If-Range`. Expected:
  `206` then full `200`. Basis: conditional range.
- **DL-06 — Conditional GET.** Send `If-None-Match` with the current ETag.
  Expected: `304` with no body. Basis: caching contract.
- **DL-07 — Content-Disposition.** Download a file whose name contains `"`,
  `\r\n`, non-ASCII and a semicolon. Expected: CR/LF and quotes stripped, RFC 5987
  fallback present, no header injection. Basis: `asset.rs` sanitization.
- **DL-08 — Redirects.** Follow `GET /asset/{image,audio,video}/{id}/file`.
  Expected: `303` to the canonical file resource, and the destination enforces
  authorization. Basis: redirect contract.
- **DL-09 — Safe methods.** Send `HEAD` and `OPTIONS` to content routes. Expected:
  documented status, `Allow` where applicable, no unauthenticated bytes. Basis:
  method handling.
- **DL-10 — Authorization is per request.** Revoke a grant, then reuse a URL and
  an `If-None-Match` validator. Expected: `403` (or `404`), not `304` from cache.
  Basis: per-request decision.

## MED — Media processing

- **MED-01 — Argument safety.** Upload a file named `clip; touch pwned &.mp4` and
  complete it. Expected: probe failure or success, but no file `pwned` in the
  library root. Basis: single-argv invocation.
- **MED-02 — Protocol allow-list.** Upload a container that references an HTTP
  source. Expected: probe fails; no outbound request observed. Basis:
  `-protocol_whitelist file`, `OBS-008`.
- **MED-03 — Resource bounds.** Upload a container with a huge declared duration
  or frame count. Expected: bounded by the 30 s timeout, the 1 MiB stdout cap and
  `-max_alloc`, never a 500. Basis: probe bounds.
- **MED-04 — Malformed container.** Upload truncated and zero-stream files.
  Expected: `4xx` at completion, no panic, no internal error detail. Basis: probe
  failure mapping.
- **MED-05 — Concurrency.** Trigger five probes at once. Expected: four run, the
  fifth waits for admission and fails within the admission timeout. Basis:
  concurrency limit.
- **MED-06 — Output cap.** Craft metadata above 1 MiB. Expected: rejected without
  buffering the whole output. Basis: stdout cap.
- **MED-07 — Admission.** Hold four probes open and issue a fifth. Expected: a
  bounded wait, then refusal — never an unbounded queue. Basis: admission timeout.
- **MED-08 — Image decode.** Upload a decompression bomb and a truncated image.
  Expected: timeout or rejection, no memory blow-up. Basis: in-process decode
  bounds.
- **MED-09 — Zero-byte and text-as-media.** Upload a zero-byte file and a text
  file declared as video. Expected: `4xx`, no stored row. Basis: probe gating.
- **MED-10 — Sandbox honesty.** Record that the parser is not sandboxed (issue
  #242) and that only protocol, time, output and concurrency are bounded.
  Expected: the report repeats this limitation; never a claim of isolation.
  Basis: `OBS-008`.

## HTTP — HTTP surface

- **HTTP-01 — No CORS.** Send `OPTIONS` with `Origin` and `Access-Control-Request-Method`. Expected: no `Access-Control-Allow-*`; a `405`/`401` rather than a permissive preflight. Basis: accepted posture 5.
- **HTTP-02 — No security headers.** Inspect responses on `/health`, login and a
  content route. Expected: absent; record as accepted posture 5, not a finding.
- **HTTP-03 — Slowloris.** Open a connection and drip headers. Expected: record
  the lifetime; no server-side timeout exists (accepted posture 6). A termination
  only from the proxy is recorded as such.
- **HTTP-04 — URI length.** Send a URI just under and just over 64 KiB. Expected:
  `414` over the limit, before routing. Basis: parser limit.
- **HTTP-05 — Body limits.** Send a 2 MiB body to a normal route and a chunk route,
  then exceed the chunk size. Expected: `413` at the documented boundaries. Basis:
  `DefaultBodyLimit`.
- **HTTP-06 — Error envelope.** Provoke `400`, `401`, `403`, `404`, `405`, `413`,
  `415`, `422`, `429` and `500`. Expected: `{error, _links.self}`, no query string
  in `self`, no framework or database detail. Basis: `hal_errors`.
- **HTTP-07 — Method handling.** `PUT` a `GET`-only route. Expected: `405` with
  `Allow`, in the same envelope. Basis: `hal_errors`.
- **HTTP-08 — Challenge header.** A `401` must carry `WWW-Authenticate: Bearer`.
  Expected: present. Basis: `REQ-API-023`.
- **HTTP-09 — Path encodings.** Request `%2e%2e`, `%252e`, `%00`, `//`, a trailing
  slash, mixed case and a Unicode normalisation trick against a real route.
  Expected: `404`/`400`, no traversal, no route confusion. Basis: routing.
- **HTTP-10 — Query contract.** Send an unknown parameter, a duplicated parameter,
  and a 70 KiB query. Expected: `400` for the unknown and the oversized, a
  documented result for the duplicate. Basis: closed query set.
- **HTTP-11 — Documentation surface.** `GET /doc` and `/doc/openapi.json` on an
  `api-docs` build and on a release build. Expected: `200` then `404`. Basis:
  accepted posture 7.
- **HTTP-12 — Host handling.** Send a foreign `Host`, an absolute-form request
  URI, and a `Host` with a port. Expected: no virtual-host routing, no redirect to
  an attacker host. Basis: single-origin server.
- **HTTP-13 — Method override.** Send `X-HTTP-Method-Override: DELETE` on a `GET`.
  Expected: ignored. Basis: no override middleware.
- **HTTP-14 — Health and index.** Inspect `/health` and `/api/v1`. Expected: liveness
  and hypermedia only, no version secret, no configuration. Basis: closed public
  surface.
- **HTTP-15 — Provider reference injection.** Request
  `GET /library/movie/identify/tmdb/{reference}` with `/`, `?`, `#`, `..` and a
  full URL as `{reference}`. Expected: `4xx` or safe encoding; the provider host
  never changes. Basis: path interpolation into a fixed base.
- **HTTP-16 — Unrouted and nested paths.** Request a nonexistent path, a deep
  nested path, and a known path with an extra segment. Expected: `404` in the
  standard envelope, no stack trace. Basis: fallback handling.

## SEC — Secrets, logging and audit

- **SEC-01 — Instance state.** Inspect `state.yaml` mode and owner; attempt a
  foreign-owned or irregular file. Expected: `0600`, owner-only, startup refused
  otherwise. Basis: instance state store.
- **SEC-02 — Configuration permissions.** Inspect `config.yaml`. Expected: `0644`
  by default; record that a provider API key in a world-readable file is a local
  exposure. Basis: configuration source.
- **SEC-03 — Log redaction.** Run the IAM and UPL phases, then grep the live log
  for tokens, passwords, the pepper, the signing secret, query strings, file names
  and request bodies. Expected: none present. Basis: `OBS-004`, `OBS-003`.
- **SEC-04 — Security floor.** Start with a log filter that targets `security`.
  Expected: startup rejection. Basis: `OBS-007`.
- **SEC-05 — One event per denial.** Cause one `403` and inspect the log.
  Expected: exactly one `security` event with actor, action and target. Basis:
  `REQ-AUTHORIZATION-038`.
- **SEC-06 — Filtered listing is silent.** Cause a listing filter and inspect the
  log. Expected: no `authz_failed`. Basis: `REQ-AUTHORIZATION-039`.
- **SEC-07 — Error logging.** Force a storage or parse failure. Expected: the log
  carries a stable kind, never the rendered database or filesystem message.
  Basis: `OBS-002`, `OBS-003`.
- **SEC-08 — Setup token exposure.** With `KEEP_SETUP_TOKEN=1`, inspect stdout,
  the log file and the database. Expected: printed once to stdout, absent from the
  log file and from any table. Basis: one-time setup token.
- **SEC-09 — Error echo.** Send a malformed JSON body containing a token and a
  path. Expected: the response and the log never echo them. Basis: rejection
  classification.
- **SEC-10 — Secret-bearing `Debug`.** A `500` triggered by a configuration path
  must not print `Configuration`, `Credential` or `IssuedToken` contents.
  Expected: redacted. Basis: `OBS-004`.
- **SEC-11 — Stored-path disclosure.** Cross-check UPL-11 against the log and the
  listing response. Expected: one finding covering both, not two. Basis: evidence
  hygiene.
- **SEC-12 — No secret endpoint.** Request the API index and every metadata route
  for configuration or secret material. Expected: none. Basis: closed public
  surface.

## DEP — Deployment

- **DEP-01 — Container identity.** Inspect the running container: user, groups,
  capabilities. Expected: `10001:10001`, non-root, no extra capability. Basis:
  `Dockerfile:42`.
- **DEP-02 — Release build.** Inspect a release image for `test-seed`, `api-docs`
  and the seed fixtures. Expected: absent; `/doc` `404`. Basis: `Dockerfile`.
- **DEP-03 — Bind and TLS.** Confirm `0.0.0.0:4080`, plain HTTP, no in-server
  certificate. Expected: accepted posture 1; record the deployment assumption.
  Basis: `app.rs:272`.
- **DEP-04 — Proxy trust.** With default configuration, send `X-Forwarded-For`
  from an untrusted peer. Expected: ignored. Basis: accepted posture 13.
- **DEP-05 — Health probe.** Inspect the container healthcheck and `/health`.
  Expected: unauthenticated liveness only, no data. Basis: `get_health.rs`.
- **DEP-06 — Resource limits.** Inspect the container and the server: memory, CPU,
  file descriptors, thread limits. Expected: record what is absent; an
  authenticated user can allocate sparse uploads and open probes. Basis: no limits
  configured.
- **DEP-07 — Media toolchain.** Confirm `ffprobe` is present and pinned; confirm
  no shell is invoked. Expected: one binary, one argv contract. Basis:
  `Dockerfile:25-29`.
- **DEP-08 — Writable paths.** Inspect `data/`, `media/`, `logs/` permissions in
  the container. Expected: writable only by the service user, no world-write.
  Basis: runtime user.

## NA — Not applicable here

Each of these is recorded so a later run does not invent it. Cite the reason.

- **NA-01 — GraphQL.** The server exposes REST only; no GraphQL endpoint,
  introspection or depth attack applies.
- **NA-02 — Cookies and CSRF.** Authentication is a bearer header; there is no
  cookie jar, so CSRF and `SameSite` checks do not apply.
- **NA-03 — MFA.** Not implemented; there is no second factor to bypass.
- **NA-04 — Cloud storage.** The library is a local filesystem tree; no bucket
  policy or signed URL exists.
- **NA-05 — Multipart uploads.** Uploads are a JSON declaration plus raw
  `application/octet-stream` chunks; multipart parsing is not in the path.
- **NA-06 — Unsafe deserialization.** Request bodies are JSON; no pickle, YAML or
  native serialization is accepted from clients.
- **NA-07 — Template injection.** No templating engine renders client input.

## Coverage record

Every check above appears once in the report's coverage table. `skipped` must
carry a reason — no Kali image, no Docker, a release-only check on a dev build, a
check that needs filesystem access the run did not have. Silence is not a pass.

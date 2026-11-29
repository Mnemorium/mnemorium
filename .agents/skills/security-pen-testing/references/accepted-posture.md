# Accepted posture

The behaviours below are deliberate. A run that reports one of them as a
vulnerability has produced noise, not a finding. Cite the entry, verify it still
holds, and only then decide the verdict.

## How to use this file

1. Find the behaviour you observed in the table.
2. **Read the citation.** If it no longer matches the code or the specification,
   the behaviour is a `regression` — the acceptance is stale.
3. If it matches, the observation is `by-design` and does not enter the findings
   list. It may appear in the coverage table as `pass (accepted)`.
4. If a behaviour looks intended but no row accepts it, it is
   `undocumented-accepted`: report it as a documentation recommendation, not a
   vulnerability.

Re-verify every citation at the start of a run. Specifications and line numbers
move; a citation that resolves to something else is itself the finding.

## Registry

| #  | Behaviour | Status | Citation | A run must still verify |
| -- | --------- | ------ | -------- | ----------------------- |
| 1  | No TLS inside the server; plain HTTP on `0.0.0.0:4080`; TLS is delegated to a reverse proxy | by-design | `src/lib/app.rs:272` (bind), `Dockerfile:35` (expose), no `rustls`/`native-tls` dependency | That no route assumes a scheme, and that `X-Forwarded-Proto` is not trusted for authorization decisions |
| 2  | No logout and no token revocation | by-design | `REQ-AUTHENTICATION-012`, `openspec/specs/authentication/spec.md` | That a token for a deleted account is rejected (`IAM-15`), and that the TTL is the documented default (`IAM-16`) |
| 3  | Token regeneration leaves the previous token valid until expiry | by-design | `REQ-AUTHENTICATION-013` | That the regenerated token carries the same subject and a fresh expiry |
| 4  | Changing a credential does not invalidate tokens already issued | by-design | `REQ-AUTHENTICATION-012`, scenario 012-A | That the old password stops working while the old token still resolves |
| 5  | No CORS and no browser security headers (HSTS, CSP, `X-Content-Type-Options`, `X-Frame-Options`, `Referrer-Policy`) | by-design | API-only server; no browser client in this repository; no header middleware in `src/` | That no route emits `Access-Control-Allow-*`, and that an `OPTIONS` request is not answered as a permissive preflight |
| 6  | No request or header timeouts (`axum::serve` without a `TimeoutLayer`) | undocumented-accepted | `src/lib/app.rs:322-327`; no `tower-http` dependency | That a slow-header connection eventually dies at the reverse proxy, or record the exposure |
| 7  | `/doc` and `/doc/openapi.json` are public on `api-docs` builds | by-design for `api-docs` builds only | `src/lib/infrastructure/inbound/rest/handler.rs:248-263`; release image builds with empty `CARGO_FEATURES` (`Dockerfile:12-20`) | That a release image answers `404` on both (`DEP-02`). A release build that serves them is a `regression` of `REQ-API-025` |
| 8  | ffprobe runs unsandboxed, bounded by protocol allow-list, wall clock, output cap and concurrency | by-design, residual recorded | `OBS-008`, `docs/development/TechnicalDesign.md` (untrusted-input section), issue #242 | That the allow-list, timeout, stdout cap and concurrency limit still hold. Never claim process isolation |
| 9  | Unknown user and wrong password return the same `401` after comparable work | by-design | `REQ-AUTHENTICATION-005`; decoy hash in `src/lib/application/use_case/login_user.rs` | That the timing gap stays comparable and the body is byte-identical |
| 10 | Server errors return a generic `500` body with no framework, database or filesystem detail | by-design | `src/lib/infrastructure/inbound/rest/api_error.rs:52-240` | That no rejection path echoes the input or the internal error |
| 11 | An upload is readable and writable only by its owner — Root included | by-design | `REQ-AUTHORIZATION-015`; `docs/Permissions.md` resolution order | That a non-owner, including Root, gets the documented denial on read, chunk write, complete and delete |
| 12 | Password policy: at least eight characters and at least one non-alphanumeric | by-design | `REQ-AUTHENTICATION-018`; `src/lib/domain/service/password_policy.rs` | That registration, setup and credential rotation all apply it, and that a rejected change is atomic |
| 13 | Login and setup are limited per client address; login is also limited per account; `trusted_proxies` defaults to empty | by-design | `src/lib/domain/model/configuration.rs:442-526`; `src/lib/infrastructure/outbound/file_system/default_config.yaml:63-66` (the repository-root `config.yaml` is stale — never cite it) | That the limits are active, that `X-Forwarded-For` is ignored when the peer is untrusted, and that an unknown identifier is throttled without revealing existence |
| 14 | Request logging records the method and path only; query strings and file names never reach a log sink | by-design | `OBS-003`; `src/lib/infrastructure/inbound/rest/middleware/trace.rs` | That no other log site emits a query string, a raw file name, a token or a secret (`SEC-03`) |
| 15 | Setup token is eight Crockford-base32 characters, single-use, with a limited lifetime | by-design | `REQ-AUTHENTICATION-019`–`021`; `src/lib/domain/service/setup_token.rs` | That it is single-use, expires, and is not accepted as a session token (`IAM-01`–`IAM-05`) |

## Not accepted — a finding on sight

The registry above is a closed list. These are **not** covered by any row, and
observing one is a `defect` or a `regression`:

- Any operation reachable without a bearer token beyond `/health`, the API index,
  login, setup, and the two `/doc` routes on an `api-docs` build
  (`REQ-API-025`).
- Any resource read, write or listing that crosses an ownership or grant boundary,
  including through a list endpoint or a hypermedia link.
- Any path that escapes `media/` when reading stored content, or any file name
  accepted by upload that contains a separator, `..`, a leading dot or a NUL.
- Any token, password, pepper, signing secret or provider key in a log line, an
  error body, an evidence file or the report.
- Any `TEST`- or `PERF`-seeded account or library row present in a release image.
- Any permission grant created over HTTP that the permission API is documented to
  reject: `Owner`, `ManagePermissions`, `ChildKind::Admin`, principal `Root`, or a
  `Deny` through `/share`.
- Any request that hangs indefinitely because a body or header never completes,
  when the reported exposure reaches a release configuration.
- Any response that returns another user's content, metadata or stored path
  without the action that authorizes it.

## When the registry itself is wrong

If a row cites a requirement that has been deleted, renamed or contradicted —
the security section was removed from `TechnicalDesign.md` once already — then the
row is stale. Record it as:

- `regression`, when a released behaviour no longer matches the citation;
- `undocumented-accepted`, when the behaviour is deliberate but the citation
  cannot be produced.

Then recommend the exact row edit: behaviour, status and the document that should
accept it. Do not silently widen the registry to make a finding disappear.

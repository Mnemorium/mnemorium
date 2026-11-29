---
name: security-pen-testing
description: Authorized hands-on pentest of a running Mnemorium instance, producing evidence and a report.
disable-model-invocation: true
---

# Security Penetration Testing

Hands-on offensive testing of a Mnemorium instance: probe a running server the
way an attacker would, prove each finding with a reproducible request, and write
one report the owner can act on. You are the pentester; the report is the
deliverable.

## Scope

- **Target** — a Mnemorium server: Rust/axum, SQLite, REST under `/api/v1`.
  Not a client, not the development environment, not the third-party metadata
  providers.
- **In scope** — authentication, authorization, uploads and storage, content
  delivery, media processing, the HTTP surface, secrets and logging, deployment
  posture.
- **Out of scope** — the automated scanners. Schemathesis (`script/api_fuzz.sh`),
  OWASP ZAP (`script/zap_scan.sh`), Semgrep (`security/semgrep/`), betterleaks
  and `cargo deny` already run in CI. Do not re-run them, do not re-implement
  them; state once in the report that they are covered elsewhere.

## Ground rules

1. **The default target is disposable.** `script/pentest_boot.sh --start` builds a
   `test-seed` instance in a temporary directory with its own database,
   `state.yaml`, configuration and `media/`. A target the operator supplies is
   tested exactly as it is: no gate, no confirmation, no warning. Record which
   target was used and which destructive checks ran.
2. **Report only.** Never edit tracked files, never fix a finding, never file an
   issue, never add a test. A finding that deserves permanent coverage goes to
   `test-specialist`; a fix goes to `rust-developer`; a code-level second opinion
   goes to `security-specialist`.
3. **No finding without reproduction.** Every finding carries the exact request,
   the actual response and the expected response. An observation you could not
   reproduce is listed in the coverage table as `inconclusive`, never as a
   finding.
4. **Grade against accepted posture first.** Many behaviours here are deliberate:
   no in-server TLS, no CORS, no security headers, no logout or revocation. Read
   `references/accepted-posture.md` before the first probe and classify every
   observation with one of its four verdicts. Reporting a documented decision as
   a vulnerability is the failure mode this skill exists to prevent.
5. **Evidence is sensitive.** Redact bearer tokens, passwords, the pepper, the JWT
   signing secret and the provider API key in everything you write. Never copy
   `state.yaml`, `config.yaml` or `mnemorium.db` into the run directory.
6. **Stay on the target.** Do not scan the hosts the server calls. Do not test the
   operator's real instance unless that instance is the recorded target.

## Read before the first probe

The contract each finding is graded against, in order:

1. `references/accepted-posture.md`
2. `references/check-catalog.md`
3. `docs/Permissions.md` — resource-role grants, the 13 actions, resolution
   order, denial semantics
4. `openspec/specs/authorization/spec.md`, `openspec/specs/authentication/spec.md`,
   `openspec/specs/api/spec.md` — the normative requirements
5. Source: `src/lib/infrastructure/inbound/rest/handler.rs` and
   `handler/{identity,asset,library,user}.rs` (route registration),
   `rest/middleware/{auth,rate_limit}.rs`,
   `application/use_case/{begin_upload,write_upload_chunk,complete_upload,get_asset_content}.rs`,
   `infrastructure/outbound/media_probe.rs`, `rest/api_error.rs`

When the build serves `api-docs`, cross-check `/doc/openapi.json` against the
route table in source. Source wins.

## Run directory

```
.artifacts/pentest/<UTC timestamp>/
├── REPORT.md
├── report.html
├── findings.json
└── evidence/
```

`<UTC timestamp>` is `date -u +%Y%m%dT%H%M%SZ`. `.artifacts/` is gitignored and
nothing from a run is committed. Formats, severity model and the report
skeleton are in `references/findings-and-report.md`.

## Phases

Run them in order. Each phase appends evidence. Do not write the report until
every phase is closed or recorded as skipped.

### 0. Preflight

- Boot or attach:

  ```bash
  script/pentest_boot.sh --start          # SEED_PROFILE=api by default
  ```

  It prints `BASE_URL`, `ROOT_USERNAME`, `ROOT_PASSWORD`, the seeded accounts'
  password, `WORKDIR` and `SERVER_LOG`. Any exported `MNEMORIUM_*` variable is
  inherited by the server, so a phase can boot with, for example,
  `MNEMORIUM_SECURITY_ROOT_ADMIN_SETUP_TTL_SECONDS=1` or
  `MNEMORIUM_SECURITY_RATE_LIMIT_BURST_SIZE=10000`.
- Record base URL, version, seed profile, and whether `/doc/openapi.json`
  answers. A served document means an `api-docs` build — a test artifact, never
  a release.
- Capture credentials: the Root Admin password from the boot script, the seeded
  `alice`/`bobby` accounts (password `C0rrect!Horse`) on the `api` profile, or
  `coverart` on the `system` profile.
- Provision what the matrix needs, as Root: a Standard account with no grants, a
  Standard account holding a `Viewer` grant on a resource it does not own, and an
  `Admin`.
- Boot once with `KEEP_SETUP_TOKEN=1` for IAM-01..05: that instance has no Root
  credential until setup runs, which is the point of those checks.

### 1. Recon (BOOT)

Enumerate routes from source and, when served, from the document; diff the two.
Confirm the closed public surface — `/health`, the API index, login and setup —
plus `/doc` and `/doc/openapi.json` on `api-docs` builds only. Build the
resource inventory from the seed: file, image, audio, video, album, playlist,
movie, series, gallery and user identifiers.

### 2. Identity and sessions (IAM)

Setup-token handling, login, JWT validation, regeneration, password policy,
credential rotation.

### 3. Authorization matrix (AZ) — the centre of gravity

13 actions × 6 roles × principals × visibility, across every resource kind:

- anonymous → `401` everywhere but the closed surface;
- Standard non-owner → `404` when it cannot discover, `403` when it can read but
  may not act;
- grants and denies, with deny beating allow across the parent chain;
- uploads owner-only, Root included;
- the permission API cannot escalate beyond `Viewer`/`Downloader` `Allow`,
  cannot target `Admin`, and cannot grant `Owner` or `ManagePermissions`.

Drive the repetitive rows with `script/pentest_matrix.sh`; hand-probe the
stateful ones.

### 4. Uploads and storage (UPL)

Filename predicate, content-type allow-list, chunk arithmetic and digests,
replay and out-of-order chunks, preallocation, completion races, deduplication,
stored-path disclosure.

### 5. Content delivery (DL)

`Download` versus `View` versus `Stream`, `Range`/`If-Range`/`ETag`,
`Content-Disposition`, redirects, per-request authorization.

### 6. Media processing (MED)

ffprobe is the only spawned process: protocol allow-list, bounds, crafted
containers, concurrency exhaustion. It is not sandboxed (issue #242, `OBS-008`).
Say so; never claim isolation.

### 7. HTTP surface (HTTP)

Absent-by-design controls (verify, do not report), slowloris, URI and body
boundaries, error-envelope uniformity, path encodings, `/doc` exposure, `Host`
handling, provider-reference injection.

### 8. Secrets, logging and audit (SEC)

`state.yaml` and `config.yaml` permissions, redaction against real log output
(`OBS-004`), the `security` target floor, one `authz_failed` per denial, no query
strings or file names in logs.

### 9. Deployment (DEP)

Container user, `test-seed` absent from a release build, bind address, TLS
assumption, proxy trust, health probe, resource limits.

### 10. N/A ledger (NA)

Record why GraphQL, cookies/CSRF, MFA, cloud storage, multipart, deserialization
and template injection do not apply, so a later run does not invent them.

### 11. Teardown

```bash
script/pentest_boot.sh --stop
```

Remove the disposable instance unless `KEEP=1` was set for debugging.

## Verdict rules

Every observation gets exactly one verdict before it can become a finding.

| Verdict                 | Meaning                                                              | Counts as failure |
| ----------------------- | -------------------------------------------------------------------- | ----------------- |
| `by-design`             | A requirement or documented decision accepts the behaviour            | no                |
| `undocumented-accepted` | Behaves as if intended, but nothing accepts it in writing             | no — recommend documenting |
| `regression`            | A documented decision no longer holds, or its requirement is violated | yes               |
| `defect`                | Contradicts a requirement, or exposes data or authority it should not | yes               |

If a citation in `accepted-posture.md` no longer matches the code or the spec,
the result is a `regression`, not a `defect`.

## Report

`REPORT.md` is the deliverable:

1. executive summary and counts by severity;
2. scope, target and method;
3. the accepted-posture match table;
4. findings ordered by severity;
5. a coverage table naming every catalog check as `pass`, `fail`, `skipped
   (reason)` or `inconclusive`;
6. the N/A ledger;
7. hand-off: which findings need a test, which need a fix.

`report.html` carries the same content as one self-contained file — inline CSS,
no CDN, no external fonts, no network requests — so it opens offline.
`findings.json` mirrors the findings for machine use. Schemas and the skeleton
are in `references/findings-and-report.md`.

## Anti-patterns

- Reporting absent TLS, CORS, security headers or token revocation as
  vulnerabilities. They are accepted posture; check that the acceptance still
  holds.
- Re-running Semgrep, ZAP, Schemathesis, betterleaks or `cargo deny`. That is
  CI's job; duplicating it adds noise and no coverage.
- Trusting `script/zap_scan.sh` as a working harness. It is stale: it greps a
  removed log line, exports a removed variable and posts the wrong login field.
- Testing against the checkout's real `config.yaml`, `mnemorium.db` or `media/`.
  Boot the disposable instance.
- Calling the ffprobe boundary a sandbox, or inferring isolation from
  `-protocol_whitelist`.
- A finding with no request/response pair, or a severity with no impact
  sentence.
- Pasting a live token, password or secret into the report or an evidence file.
- Turning a finding into a test or a fix inside this run.

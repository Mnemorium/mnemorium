# Findings and report

The report is a decision document, not a log. It has to let an owner who did not
watch the run decide what to fix first, and let an engineer reproduce every
claim without asking a question.

## Run directory

```
.artifacts/pentest/<UTC timestamp>/
├── REPORT.md
├── report.html
├── findings.json
└── evidence/
    ├── AZ-05.http
    ├── AZ-05.txt
    └── ...
```

Create it with:

```bash
RUN=".artifacts/pentest/$(date -u +%Y%m%dT%H%M%SZ)"
mkdir -p "${RUN}/evidence"
```

`.artifacts/` is gitignored. Nothing from a run is committed, linked from a
tracked document, or pasted into an issue.

## Finding identifiers

Use the identifier of the catalog check that produced the finding (`AZ-05`,
`MED-03`). When one check yields several distinct defects, suffix them
(`UPL-01a`, `UPL-01b`) and keep the base id in the `check` field. Never invent a
new family.

## Verdicts

Copy the four verdicts from `accepted-posture.md` exactly: `by-design`,
`undocumented-accepted`, `regression`, `defect`. Only `regression` and `defect`
enter the findings list. The other two are coverage rows and, for
`undocumented-accepted`, a documentation recommendation in the hand-off.

## Severity

| Severity | Criteria | Examples here |
| -------- | -------- | ------------- |
| `critical` | Unauthenticated compromise of the instance, or full read/write of every user's data | Auth bypass, a strategy that yields the Root token, a path escape that reads `state.yaml` |
| `high` | Authenticated privilege escalation, or read/write outside the caller's grants across accounts | Any `AZ` failure that crosses an account, a stored-path or content leak, a secret in a log |
| `medium` | Bounded weakness needing an authenticated account or a precondition | Rate-limit bypass, an authenticated DoS, information disclosure of library layout |
| `low` | Hardening gap with no demonstrated path to authority or data | Weak rejection of a malformed header, cache-validator leakage of existence |
| `info` | A fact worth recording, no risk | Accepted posture verified, a documented limitation confirmed |

Assign severity to the **demonstrated** impact, not to the class of bug. A
missing check that cannot be reached from a request is `info`, not `high`.
CVSS is optional: include a vector only when the finding maps cleanly to a CWE
and the score adds information. Never include a score you did not compute.

## Finding fields

Every finding carries all of these, in this order:

| Field | Content |
| ----- | ------- |
| `id` | Catalog-derived identifier |
| `title` | One line naming the behaviour, not the category (“Bobby can download Alice's private file”, not “Broken access control”) |
| `check` | The catalog check it came from |
| `verdict` | `defect` or `regression` |
| `severity` | From the table above |
| `endpoint` | Method and path, with the identifier variables kept symbolic |
| `principal` | The caller that demonstrates it (`anonymous`, `alice`, `bobby`, `admin`, `root`) |
| `preconditions` | Grants, visibility, configuration, data needed to reproduce |
| `observed` | What happened, one paragraph |
| `expected` | What the requirement or the accepted-posture row says should happen |
| `basis` | The rule, requirement or citation the expectation rests on |
| `evidence` | Path under `evidence/` |
| `impact` | One or two sentences on what an attacker gets |
| `remediation` | The smallest change that closes it |
| `repro` | A copy-pasteable command block |

A finding missing any field is a draft. Drafts do not go into the report.

## Evidence files

Two files per finding:

- `evidence/<id>.http` — the raw exchange. One request, one response, exactly as
  sent and received, with the redactions below applied. Include the request line,
  headers, body, status line, response headers and the relevant body bytes.
- `evidence/<id>.txt` — the notes: preconditions, what was tried, what was
  skipped, and the tool output when a tool was involved.

For matrix runs, keep the generated Markdown table in `evidence/<family>.matrix.md`
and reference the failing rows from the findings.

## Redaction

Apply before anything is written:

| Value | Replacement |
| ----- | ----------- |
| `Authorization: Bearer <token>` | `Authorization: Bearer <redacted>` |
| Passwords, setup tokens, `jwt_secret`, `pepper`, provider API key | `<redacted>` |
| Session-like hex or base64 strings longer than 32 characters | `<redacted:length>` |
| Cookie values (none exist, but a stray proxy header may) | `<redacted>` |
| Real usernames or emails that are not seeded fixtures | `<redacted:user>` |

Never keep a prefix or a suffix of a secret “for context”. Replace the whole
value. The run's own test tokens are secrets too: redact them, because evidence
files outlive the instance.

## REPORT.md skeleton

```markdown
# Penetration test — Mnemorium <version>

> Tested <date> by <operator> against <target>. This was an authorized test of an
> instance the operator owns.

## Executive summary

<Three to five sentences: what the instance is, what was tested, the worst thing
found, and whether anything blocks a release.>

| Severity | Count |
| -------- | ----- |
| Critical | 0 |
| High | 0 |
| Medium | 0 |
| Low | 0 |
| Info | 0 |

## Scope and method

- **Target:** <base URL>, <version>, build features, seed profile
- **Method:** grey-box — source and specification read first, then live probing
- **Out of scope:** automated scanners already in CI (Schemathesis, ZAP, Semgrep,
  betterleaks, cargo deny)
- **Destructive checks run:** <list, or none>

## Accepted posture

<table of the rows that matched, with the verdict for each>

## Findings

### <ID> — <title>

- **Verdict:** <verdict> · **Severity:** <severity> · **Check:** <check>
- **Endpoint:** <method path> · **Principal:** <principal>

<observed>

**Expected:** <expected> (<basis>)

**Impact:** <impact>

**Remediation:** <remediation>

**Reproduction:**

```bash
<repro>
```

**Evidence:** `evidence/<id>.http`, `evidence/<id>.txt`

## Coverage

| Check | Result | Note |
| ----- | ------ | ---- |
| BOOT-01 | pass | |

## Not applicable

<the NA ledger with its reasons>

## Hand-off

- **Needs a test:** <check ids>
- **Needs a fix:** <finding ids, owner>
- **Needs documentation:** <undocumented-accepted rows>
```

## report.html

One file, generated from the same content:

- inline `<style>` only; no external stylesheet, script, font or image;
- no network request of any kind, so it opens offline;
- the same sections and ordering as `REPORT.md`;
- each finding anchored by its id, with the reproduction command in a `<pre>`;
- tables readable at 320 px width;
- no JavaScript required; a details/summary collapse is the most that is allowed.

Write it by hand from `REPORT.md`. There is no Markdown-to-HTML tool in the
development environment, and adding one for this is not worth it.

## findings.json

```json
{
  "run": {
    "started_at": "2026-11-28T10:00:00Z",
    "target": "http://127.0.0.1:4080",
    "version": "0.0.0",
    "build": { "features": ["test-seed", "api-docs"], "seed_profile": "api" },
    "operator": "authorized test"
  },
  "findings": [
    {
      "id": "AZ-05",
      "title": "A Viewer grant can download the file behind an image",
      "check": "AZ-05",
      "verdict": "defect",
      "severity": "high",
      "endpoint": "GET /api/v1/asset/file/{file_id}/content",
      "principal": "bobby",
      "preconditions": "bobby holds Viewer on gallery 9001; its item is an image",
      "observed": "The response is 200 with the original bytes and Content-Disposition: attachment.",
      "expected": "403; Viewer does not include download.",
      "basis": "docs/Permissions.md role bundles",
      "evidence": "evidence/AZ-05.http",
      "impact": "A read-only grantee can exfiltrate original files.",
      "remediation": "Require Download on the file content route independently of the image View.",
      "repro": "curl -i -H 'Authorization: Bearer <redacted>' http://127.0.0.1:4080/api/v1/asset/file/9005/content"
    }
  ],
  "skipped": [
    { "check": "DEP-02", "reason": "no release image built for this run" }
  ]
}
```

Keep `skipped` complete: it is the record of what the run did not establish.

## Writing rules

- Lead with what an attacker gets, then how. Never lead with the check id.
- One finding, one defect. Split a chain into its links and name the chain in
  the summary.
- Do not soften a `critical` and do not inflate a `low`. The verdict and the
  severity are the report's only claim to authority.
- Prefer the concrete: identifiers, status codes, header names, file names.
- Never write “may”, “could” or “potentially” without saying what would make it
  so. An unreproduced possibility belongs in coverage.
- Close with the smallest next step, not a programme of work.

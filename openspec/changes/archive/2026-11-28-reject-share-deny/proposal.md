# Proposal

## Why

`POST /api/v1/identity/permission/resource/{kind}/{id}/share` publishes only `principal` and `role`, so a caller that
sends `"effect": "DENY"` is answered `200 OK` and an `ALLOW` grant is stored. An operator asking to block a user
silently grants that user read access, which REQ-AUTHORIZATION-033 forbids and the penetration-test posture lists as a
finding on sight.

## What Changes

- **The share request publishes an optional `effect`.** Absent means `ALLOW`; only `ALLOW` is accepted. `DENY` or any
  other value answers `422 Unprocessable Content` and stores nothing.
- **The specification names the refusal.** REQ-AUTHORIZATION-033 gains SCN-AUTHORIZATION-033-D and the system suite
  proves that a refused `DENY` leaves no grant behind.
- **The use case keeps storing `ALLOW`.** `ShareResourceCommand` is unchanged; the hardcoded `GrantEffect::Allow` stays
  as defence in depth.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `authorization`: a share naming a `DENY` effect is refused with `422` and stores nothing.

## Impact

- `src/lib/infrastructure/inbound/rest/handler/identity.rs` and `.../identity/post_permission_share.rs`: the
  `ShareEffectWire` wire type, the raw-value parser, the optional `effect` member and the operation description.
- `test/system/authorization.py`: the end-to-end refusal proof.
- `docs/Permissions.md`: the accepted and refused effect values.

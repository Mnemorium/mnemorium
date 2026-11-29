# Tasks

## 1. Refuse a DENY effect on the share endpoint

- [x] 1.1 Add the `ALLOW`-only `ShareEffectWire` and the raw-value `parse_share_effect` parser.
- [x] 1.2 Publish the optional `effect` member on `ShareRequest` and reject a non-`ALLOW` value before the use case.
- [x] 1.3 Prove SCN-AUTHORIZATION-033-D in the system suite and state the refused value in `docs/Permissions.md`.

# Spec Delta

## MODIFIED Requirements

### Requirement: REQ-LOGGING-010 — The catalog is closed and complete

Every emitted event SHALL be one the security-event catalog declares, SHALL target the reserved `security` target, and
SHALL carry the declared severity and exactly the declared fields. The server SHALL emit no undeclared event and SHALL
emit every declared event.

#### Scenario: SCN-LOGGING-010-B — A declared event carries its declared shape

- **WHEN** a catalogued event is emitted
- **THEN** it targets `security` at the declared severity with exactly the declared fields

#### Scenario: SCN-LOGGING-010-C — A denial names the action and the resource

- **WHEN** an authorization decision denies an action
- **THEN** the record carries the action's catalog wire name and the target's resource kind and identifier

The security-event catalog:

| Event                            | Severity | Fields                                                                             | Recorded when                                                                               |
| -------------------------------- | -------- | ---------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| `input_validation_failed`        | `warn`   | `field`, `reason`                                                                  | a client-supplied value fails validation in a handler or use case                           |
| `enum_validation_failed`         | `warn`   | `field`, `reason`                                                                  | a discrete, finite list (for example `Role`) rejects a value                                |
| `output_validation_failed`       | `warn`   | `reason`                                                                           | stored data fails to decode, or an integrity check fails                                    |
| `authn_succeeded`                | `info`   | `actor`                                                                            | a credential is accepted                                                                    |
| `authn_failed`                   | `warn`   | `reason`                                                                           | a credential is rejected; one reason, never distinguishing a bad identity from a bad secret |
| `authz_failed`                   | `warn`   | `actor`, `action`, `target`                                                        | an authorization decision denies an action                                                  |
| `session_validation_failed`      | `warn`   | `reason`                                                                           | a token is missing, invalid or expired                                                      |
| `rate_limit_exceeded`            | `warn`   | `route`, `reason`                                                                  | a request is rejected by a rate limiter                                                     |
| `limit_exceeded`                 | `warn`   | `source`, `reason`                                                                 | a request body or query string exceeds a configured size limit                              |
| `metadata_provider_fallback`     | `warn`   | `provider`, `classification`                                                       | a metadata provider is skipped because of a classified failure                              |
| `metadata_provider_unconfigured` | `warn`   | `provider`                                                                         | a lookup names a metadata provider that is not configured                                   |
| `metadata_genre_unmatched`       | `debug`  | `count`                                                                            | a metadata provider reports a genre outside the shared vocabulary                           |
| `metadata_artwork_failed`        | `warn`   | `provider`, `reason`                                                               | artwork a provider reports cannot be downloaded or accepted                                 |
| `deserialization_failed`         | `warn`   | `source`, `reason`                                                                 | a JSON body or the configuration fails to deserialize                                       |
| `extractor_fault`                | `error`  | `reason`                                                                           | an inbound extractor rejects a request for a server-side fault                              |
| `ingest`                         | `info`   | `registered`, `completed`, `untouched`, `changed`, `missing`, `removed`, `skipped` | a library ingest operation (scan or observed change) finishes; never a file name or path    |
| `ingest_fault`                   | `warn`   | `kind`, `operation`                                                                | the change observer degraded (a failed watch registration, a watcher error or overflow)     |
| `application_error`              | `error`  | `operation`                                                                        | a use case originates an internal `Unknown`                                                 |
| `port_fault`                     | `error`  | `kind`, `operation`                                                                | an outbound adapter maps a dependency failure                                               |
| `constraint_rejected`            | `warn`   | `kind`, `operation`                                                                | an outbound adapter maps an expected constraint to a business result                        |
| `token_provider_fault`           | `error`  | `kind`                                                                             | the inbound token boundary receives an operational fault from the token provider            |
| `lifecycle`                      | `info`   | `component`, `outcome`                                                             | startup, shutdown or logging initialization                                                 |
| `user_admin`                     | `info`   | `actor`, `action`, `target`                                                        | a user is created, updated or deleted, a role or credential changes                         |
| `secret_initialized`             | `info`   | `component`                                                                        | the pepper or the signing secret is generated when the instance identity is created         |
| `credential_rotated`             | `info`   | `actor`                                                                            | a password is replaced or rehashed                                                          |
| `token_regenerated`              | `info`   | `actor`                                                                            | a caller regenerates its access token                                                       |
| `upload`                         | `info`   | `actor`, `upload`, `outcome`                                                       | an upload is accepted, a chunk written, an upload completed or cancelled                    |
| `upload_reap`                    | `info`   | `expired`, `orphaned`, `unsealed`                                                  | an upload reaping run finishes; aggregate counts only, never a file name or path            |
| `suspicious_business_logic`      | `warn`   | `actor`, `action`, `reason`                                                        | an action is out of order, nonsensical in context, or exceeds a limit                       |
| `sensitive_data_access`          | `debug`  | `actor`, `object`                                                                  | a request reads personal data                                                               |
| `system_object`                  | `info`   | `object`, `action`                                                                 | a system-level object is created (the instance identity, the Root Admin)                    |
| `unexpected_http_method`         | `warn`   | `method`, `path`                                                                   | a request uses a method the route does not support                                          |

The `authz_failed` fields are a closed vocabulary of the resource-and-grant engine: `action` is the catalog action's
stored wire name (`REQ-AUTHORIZATION-006`), and `target` is the addressed resource's kind and identifier written
`<RESOURCE_KIND>:<id>` (for example `GALLERY:12`).

Events with no surface in this server are deliberately absent: import/export, network and TLS failures, payment,
geolocation and consent, fraud, excessive use, and key rotation.

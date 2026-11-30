# Spec Delta

## MODIFIED Requirements

### Requirement: REQ-USER-010 — The user collection is accessible with or without filters

The user collection SHALL be accessible to a caller holding `Discover` on the account collection, and SHALL answer
`403 Forbidden` to every other caller without reading an account. For a caller it admits, the collection SHALL answer
`200 OK` with every account when no filter is supplied, and with the accounts matching every supplied filter when one or
more of `username`, `email` and `role` is supplied. An `email` filter SHALL match case-insensitively, and an empty
result SHALL carry no items.

#### Scenario: SCN-USER-010-A — No filter returns every account

- **WHEN** the collection is requested without a filter by a caller holding `Discover` on it
- **THEN** every account appears as an item

#### Scenario: SCN-USER-010-B — Filters narrow the result

- **WHEN** the collection is requested with a `username`, `email` or `role` filter
- **THEN** only the accounts matching every supplied filter appear

#### Scenario: SCN-USER-010-C — Empty result

- **WHEN** no account matches the filters
- **THEN** the system answers `200 OK` with no items

#### Scenario: SCN-USER-010-D — Malformed filter

- **WHEN** a filter carries a username outside the length bounds, an invalid email address or an undeclared role
- **THEN** the system answers `422 Unprocessable Content`

#### Scenario: SCN-USER-010-E — The email filter ignores case

- **WHEN** the collection is requested with an `email` filter that differs from a stored address only by case
- **THEN** the matching account appears

#### Scenario: SCN-USER-010-F — A caller without the gate is refused

- **WHEN** a Standard User with no grant on the account collection lists the accounts
- **THEN** the system answers `403 Forbidden` and returns no account

### Requirement: REQ-USER-023 — A caller reads its own account

A caller SHALL read its own `User` resource regardless of its grants, including when no grant covers it. Reading another
account SHALL be administration: the decision SHALL be made on that account's `User` resource, and a denial SHALL answer
`403 Forbidden` rather than concealing the account (`REQ-AUTHORIZATION-038`).

#### Scenario: SCN-USER-023-A — The own account is readable

- **WHEN** a Standard User with no grant reads its own account
- **THEN** the system returns `200 OK`

#### Scenario: SCN-USER-023-B — Another account follows the grants

- **WHEN** a Standard User with no grant reads another account
- **THEN** the system returns `403 Forbidden`

## REMOVED Requirements

### Requirement: REQ-USER-011 — A caller reads its own account

**Reason**: `REQ-USER-023` states the same own-account read and adds its authorization consequence, so two requirements
carried one behaviour with no rule for which is authoritative.

**Migration**: No action. `SCN-USER-023-A` proves the own-account read that `SCN-USER-011-A` proved.

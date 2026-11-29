# Spec Delta

## MODIFIED Requirements

### Requirement: REQ-AUTHORIZATION-033 — The share endpoint adds and revokes read grants

`POST /api/v1/identity/permission/resource/{kind}/{id}/share` SHALL add or update one `Viewer` or `Downloader` `Allow`
grant, and `DELETE .../share/{grant_id}` SHALL revoke it. A caller SHALL need `Share` or `ManagePermissions`, and the
endpoint SHALL NOT grant a higher role or a `Deny`.

#### Scenario: SCN-AUTHORIZATION-033-A — A manager shares a viewer

- **WHEN** a caller holding `Manager` shares `Viewer`
- **THEN** the grant is stored

#### Scenario: SCN-AUTHORIZATION-033-B — Sharing cannot escalate

- **WHEN** a caller holding `Share` shares a role outside the two read roles the request publishes
- **THEN** the system answers `422 Unprocessable Content` and stores nothing

#### Scenario: SCN-AUTHORIZATION-033-C — A share is revoked

- **WHEN** a caller holding `Share` deletes the grant it may revoke
- **THEN** the grant is removed

#### Scenario: SCN-AUTHORIZATION-033-D — A share cannot deny

- **WHEN** a caller submits a share naming a `DENY` effect
- **THEN** the system answers `422 Unprocessable Content` and stores nothing

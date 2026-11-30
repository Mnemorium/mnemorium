# Spec Delta

## MODIFIED Requirements

### Requirement: REQ-MEDIA-INGEST-005 — Only supported image, video and audio files are registered

The system SHALL register only a file whose determined media type is an image, a video or an audio type, is a type the
supported set contains, and reports measurements the server can represent. Any other file SHALL be skipped, SHALL NOT
produce an error the scan reports as a failure, and SHALL NOT stop the scan.

#### Scenario: SCN-MEDIA-INGEST-005-A — A file that is not media is skipped

- **WHEN** the scan examines a file whose content is not an image, a video or an audio type
- **THEN** nothing is registered for it
- **AND** the scan continues with the remaining files

#### Scenario: SCN-MEDIA-INGEST-005-B — A media type the server does not support is skipped

- **WHEN** the scan examines a file whose content is an image, video or audio type the supported set does not contain
- **THEN** nothing is registered for it
- **AND** the scan continues with the remaining files

#### Scenario: SCN-MEDIA-INGEST-005-C — Unsuitable files do not abort the scan

- **WHEN** the scan meets several unsuitable files among suitable ones
- **THEN** each suitable file is still registered

#### Scenario: SCN-MEDIA-INGEST-005-D — An unrepresentable measurement is skipped

- **WHEN** the scan examines an accepted media file whose content reports a measurement the server cannot represent
- **THEN** neither the file record nor the media row is stored for it
- **AND** the scan continues with the remaining files

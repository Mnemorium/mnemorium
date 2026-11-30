# Spec Delta

## MODIFIED Requirements

### Requirement: REQ-DOWNLOAD-004 — Content is streamed in bounded chunks

The system SHALL serve the stored bytes of the addressed file unchanged, whole or as the requested range. It SHALL read
them in bounded chunks, so no request holds the whole content in memory. A `HEAD` request SHALL answer with the same
headers as `GET` and no body.

#### Scenario: SCN-DOWNLOAD-004-A — Content streams in bounded chunks

- **WHEN** a caller reads content it may read
- **THEN** the system streams the stored bytes unchanged, whole or as the range the request names, in bounded chunks

#### Scenario: SCN-DOWNLOAD-004-B — A HEAD request answers without content

- **WHEN** a caller sends `HEAD` to a content route it may read
- **THEN** the system answers with the response headers and no body

#### Scenario: SCN-DOWNLOAD-004-C — Content is read in bounded chunks

- **WHEN** the content is larger than the reader's buffer
- **THEN** the reader yields it in bounded pieces and never holds the whole content in memory

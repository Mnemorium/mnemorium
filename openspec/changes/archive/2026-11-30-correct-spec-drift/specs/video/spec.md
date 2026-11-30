# Spec Delta

## MODIFIED Requirements

### Requirement: REQ-VIDEO-002 — A video reports its characteristics

A video SHALL report a codec, a colour identifier from the stored vocabulary, a non-negative duration in milliseconds, a
positive frame count, a positive width and height in pixels, and a scan type of `PROGRESSIVE`, `INTERLACED`, `MBAFF` or
`PAFF`. A duration, frame count, width and height SHALL be finite. A video SHALL NOT carry a name. A measurement the
content does not report SHALL NOT be fabricated.

#### Scenario: SCN-VIDEO-002-A — The measurements are reported

- **WHEN** the system returns a video
- **THEN** the representation carries its codec, colour identifier, duration, frame count, width, height and scan type

#### Scenario: SCN-VIDEO-002-B — Scan types are the discrete set

- **WHEN** the content reports an interlaced, macroblock-adaptive or progressive scan
- **THEN** the representation carries `INTERLACED`, `MBAFF` or `PROGRESSIVE` respectively

#### Scenario: SCN-VIDEO-002-C — A video carries no name

- **WHEN** the system returns a video
- **THEN** the representation carries no name field

#### Scenario: SCN-VIDEO-002-D — An unrepresentable measurement is refused

- **WHEN** the content reports a duration, frame count, width or height that is negative, non-positive or not finite
- **THEN** no video carrying that measurement is stored or reported

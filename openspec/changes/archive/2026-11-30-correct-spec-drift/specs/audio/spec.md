# Spec Delta

## MODIFIED Requirements

### Requirement: REQ-AUDIO-002 — An audio reports its characteristics

An audio SHALL report a non-empty name and codec. It SHALL report a duration in milliseconds, a sample rate in hertz, a
bit depth and a block size when the content reports them; a duration or a sample rate SHALL be non-negative and finite,
and a bit depth or a block size SHALL be positive. A measurement the content does not report SHALL be absent, never
fabricated.

#### Scenario: SCN-AUDIO-002-A — Every measurement is reported

- **WHEN** the content reports every measurement
- **THEN** the representation carries the name, codec, duration, sample rate, bit depth and block size

#### Scenario: SCN-AUDIO-002-B — The content reports no bit depth or block size

- **WHEN** the content reports no bit depth or block size
- **THEN** the representation carries that measurement as absent rather than a fabricated value

#### Scenario: SCN-AUDIO-002-C — The content reports no duration

- **WHEN** the content reports no duration or sample rate
- **THEN** the representation carries that measurement as absent rather than a fabricated value

#### Scenario: SCN-AUDIO-002-D — An unrepresentable measurement is refused

- **WHEN** the content reports a negative or non-finite duration or sample rate
- **THEN** no audio carrying that measurement is stored or reported

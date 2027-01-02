# standards

ISO/DIN metric thread sizes and fastener dimension tables.

- `MetricSize` (`M2` .. `M20`), `ThreadHand`, `ThreadSeries`, and `ThreadSpec` with the ISO 68-1
  derived diameters, crest/root widths, lead angle, and designation string.
- Validated lookup functions for ISO 4762, ISO 4014/4017, DIN 976, ISO 4032/4035, ISO 7089,
  ISO 7090/7091/7092/7093, ISO 10642, ISO 7380, ISO 2338, DIN 125, DIN 127, DIN 440, DIN 471,
  DIN 472, DIN 557, DIN 7349, DIN 913, DIN 916, and DIN 93. Each table returns
  `Result<..., common.SpecError>`; specs expose `designation`, `standard`, `source`, and
  `metadata` (`step_common.Metadata`).

Optional parameters are positional defaults (for example `iso4032_spec(size, clearance_mm)`),
and component metadata is `step_common.Metadata` (see `docs/boundaries.md`).

Run the tests with `blood test pkg/standards` (25 tests).

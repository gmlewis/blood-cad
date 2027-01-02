# Contributing

- Use Blood for library, test and tool code; POSIX shell for scripts; Rust for the kernel
  bridge. Do not add Python.
- Run `blood check`, `blood lint` (must stay at 0 findings), `./scripts/test-all.sh`, and for
  changes that touch kernels, gears, studios, examples or generated designs run
  `./scripts/test-full.sh` (or `./scripts/test-full.sh <section>` to run one CI section).
- Never run bare `go build`; never commit generated `.step`, `.stl`, `.3mf`, `.svg`, `.png`,
  `designs/*`, `kernel/target`, or `pkg/kernel/vendor/lib/*.a` artifacts.
- Build the kernel bridge with `./scripts/build-kernel.sh` (uses `SOLIDCORE_ROOT` or
  `../storytold/solidcraft`) and the GPUI shim with `./scripts/build-gpui.sh` when working on
  studio binaries.
- Follow the Blood ownership rules in `AGENTS.md`: `move` receivers, `.clone()` for read
  parameters used in results, no `let mut`, no `as`, no `+` on `str`, no `use`.
- Tests live in `*_tests.blood` beside the package they cover; CLI contracts are exercised by
  `scripts/test-full.sh`.
- Units are millimeters and degrees at the CAD boundary, meters and radians in `urdf`. Axes are
  Z up, +X forward, +Y left; rotations compose `Rz * Ry * Rx` then translation.

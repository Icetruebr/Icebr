# ICEBR — Implementation Roadmap

This roadmap is gated: do not start a later phase by assuming an earlier phase passed. A checked box requires evidence (test output, source audit, or reproducible manual result).


## Current work note — 2026-12-14

Source-level identity and path-isolation work has started on the branch, including the runtime marker, ICEBR executable/package names, VODKA collision checks, shader-preparation data-path enforcement, and explicit-only NVIDIA driver-profile changes. These items remain **unvalidated** until the Windows build and test gates in Phase 2 pass. Do not check off an exit gate based only on source edits.

## Phase 0 — Baseline and project safety

- [x] Pin VODKA v0.7.3 and its upstream commit.
- [x] Record target hardware and performance priorities.
- [x] Document benchmark methodology.
- [x] Document save and installation safety.
- [x] Create a draft review PR for initial launcher isolation.

**Exit gate:** source baseline and project constraints are recorded.

## Phase 1 — Source and launch-pipeline audit

- [ ] Review every current ICEBR diff.
- [ ] Map launcher UI → Rust command → process spawn → runtime → game executable.
- [ ] Confirm exact runtime CLI and environment-variable contract.
- [ ] Map every writable path: settings, data, cache, logs, bindings, mods, shader replacement, saves, temp files.
- [ ] Identify every VODKA-specific product name, identifier, portable marker, folder, environment variable, update URL, package name and installer reference.
- [ ] Review dependency downloads, hashes/signatures and licenses.
- [ ] Record findings with source paths and function names.

**Exit gate:** no unknown path-sharing or launch-contract assumptions remain.

## Phase 2 — Correctness and build validation

- [ ] Run Rust formatting and lint checks.
- [ ] Run Rust unit/integration tests.
- [ ] Run frontend type-check/lint/build.
- [ ] Run Windows x64 packaging build.
- [ ] Add or update CI for the checks supported by the project.
- [ ] Resolve compile errors and test regressions.
- [ ] Test portable and installed modes using disposable directories.

**Exit gate:** clean reproducible build and tests; actual outputs recorded.

## Phase 3 — Side-by-side isolation validation

- [ ] Confirm ICEBR has a unique app identity.
- [ ] Confirm ICEBR data/cache/settings/bindings/logs are separate from VODKA.
- [ ] Confirm runtime receives the expected paths.
- [ ] Confirm no hidden fallback to VODKA directories.
- [ ] Confirm ICEBR does not modify game files.
- [ ] Confirm VODKA still launches normally.
- [ ] Confirm ICEBR launch and shutdown behavior on Windows.
- [ ] Confirm no save migration occurs automatically.

**Exit gate:** both launchers coexist safely on the same Windows machine using disposable test data.

## Phase 4 — Diagnostics and benchmark foundation

- [ ] Add version/commit and hardware diagnostics.
- [ ] Capture runtime logs and process exit status.
- [ ] Define a repeatable capture format for FPS/frame times/memory.
- [ ] Keep native and generated FPS separate.
- [ ] Record 1% lows and hitch metrics where available.
- [ ] Add exportable diagnostic bundle with user review before sharing.
- [ ] Capture VODKA baseline runs using the benchmark protocol.

**Exit gate:** reliable baseline data exists before optimization changes.

## Phase 5 — Safe configuration and profiles

- [ ] Inventory settings actually supported by the runtime.
- [ ] Validate UI values against backend/runtime allowed values.
- [ ] Create a conservative default profile for the target machine.
- [ ] Add 2x FG selection only after confirming supported native runtime path.
- [ ] Add 3x as an optional profile only after stability/latency testing.
- [ ] Make settings changes reversible and preserve unknown settings.
- [ ] Test invalid values, missing config and interrupted writes.

**Exit gate:** settings shown by ICEBR are demonstrably applied and can be rolled back.

## Phase 6 — Measured performance work

- [ ] Identify CPU/GPU/memory bottlenecks with repeatable captures.
- [ ] Change one variable at a time.
- [ ] Test warm-cache runs first; cold-cache separately.
- [ ] Compare against VODKA using the same scene and conditions.
- [ ] Reject changes that worsen frame pacing, latency, stutter, visual quality or stability.
- [ ] Document wins and regressions with raw traces.

**Exit gate:** improvements are repeatable and pass all stability gates.

## Phase 7 — Release readiness

- [ ] Finalize app identity, icons, versioning and package naming.
- [ ] Review GPL and third-party notices.
- [ ] Verify dependency provenance and redistribution rights.
- [ ] Validate clean install, upgrade, rollback and uninstall on a disposable profile.
- [ ] Confirm no game files or user saves are included.
- [ ] Publish checksums and release notes.
- [ ] Keep VODKA as rollback until the user explicitly chooses otherwise.

**Exit gate:** reproducible, documented release with no known data-loss or isolation defect.

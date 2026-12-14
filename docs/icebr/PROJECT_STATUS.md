# ICEBR — Project Status

Last reviewed: 2026-12-14

## One-line objective

Build a real, maintainable Windows launcher/runtime fork for GTA VI, based on VODKA v0.7.3, with independently managed configuration and writable state, measurable graphics/performance controls, and safe rollback.

## Repository source of truth

- Repository: https://github.com/Icetruebr/Icebr
- Working branch: `gta6-optimization`
- Upstream: https://github.com/skuza-oss/vodka
- Upstream release: `v0.7.3`
- Pinned upstream baseline: `8ae22b02f19c15bf0da60a8f0d4fb076004e88f7`
- Draft review PR: https://github.com/Icetruebr/Icebr/pull/1

## Target machine and preferences

- Windows 11
- NVIDIA GeForce RTX 5060 Ti, 8 GB VRAM
- AMD Ryzen 7 5700G, 8 cores / 16 threads
- 16 GB system RAM
- 1920x1080 target output
- DLSS Quality preferred where supported
- Frame generation: 2x as the default test target; 3x optional; 4x excluded initially
- Priority order: stability, frame pacing, image quality, latency, then peak displayed FPS

Previous VODKA observations from the user: roughly 20–25 native FPS and 45–60 displayed FPS with 2x frame generation in a particular medium/high configuration. These are unverified observations, not controlled benchmark results.

## Current verified project state

### Completed in source/repository

- [x] Repository fork and working branch exist.
- [x] Upstream baseline commit is documented.
- [x] Benchmark protocol documented.
- [x] Save and installation safety policy documented.
- [x] Target hardware profile documented.
- [x] Initial ICEBR launcher identity and writable-path isolation edits exist in the branch.
- [x] Draft PR #1 opened for review.

### Initial isolation edits requiring validation

- Tauri product name and application identifier changed to ICEBR.
- ICEBR-specific portable marker introduced.
- ICEBR-specific environment-variable names and default data/cache directories introduced in Windows path handling.
- Default bindings path moved under ICEBR data.
- Self-update path disabled in the development build.
- Windows update action removed from the exposed action list.

These are source changes only. They are not yet proven to compile or work end-to-end. In particular, confirm how the launcher passes data/cache paths to the runtime: upstream runtime may still read `LARP_DATA_DIR` and `LARP_CACHE_DIR`, so the launcher must bridge ICEBR-owned paths to the runtime's expected interface or the runtime must be changed consistently.

## Not yet completed / not yet proven

- [ ] Full audit of launcher-to-runtime process launch and environment propagation.
- [ ] Confirm all writable paths are isolated, including settings, logs, shader cache, bindings, mods, and temporary files.
- [ ] Confirm the actual game executable discovery and launch flow remains intact.
- [ ] Confirm the Rust/Tauri code compiles and tests pass on Windows.
- [ ] Confirm frontend build and packaging.
- [ ] Confirm ICEBR can install/run side-by-side with VODKA without sharing mutable state.
- [ ] Confirm settings actually applied by the runtime match the UI.
- [ ] Confirm supported DLSS and frame-generation controls and their exact implementation.
- [ ] Implement structured diagnostics and benchmark capture.
- [ ] Perform real Windows/game A/B testing.
- [ ] Build a distributable ICEBR package and validate upgrade/rollback behavior.

No ICEBR binary has been built or tested. Do not describe ICEBR as functional or faster yet.

## Immediate next actions

1. Independently audit the current diff, especially path isolation, bindings, portable mode, update handling, and process environment.
2. Resolve any mismatch between ICEBR path variables and the upstream runtime's expected variables.
3. Run formatting, unit tests, frontend checks, and Windows build checks; record actual results.
4. Verify application identity and every writable path using a disposable test profile.
5. Preserve VODKA as the known-good runtime.
6. Only then begin changing performance behavior or adding new tuning controls.

## Collaboration protocol

- This repository and these documents are the canonical project memory.
- ChatGPT is the primary implementation coordinator.
- Claude is invited first as a read-only independent reviewer; do not ask both assistants to edit the same files simultaneously.
- Reviewers must distinguish verified facts, hypotheses, and unknowns, and cite exact file paths/functions.
- Every material change should update this status and the relevant decision/test document.
- Never claim a build, test, benchmark, or in-game validation passed unless the corresponding evidence exists in the repository or CI output.

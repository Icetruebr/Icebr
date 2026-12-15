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


## Independent implementation update — 2026-12-14

The following source changes are now committed on `gta6-optimization`:

- Added an embedded `ICEBR-RUNTIME-ID` marker and made runner validation reject executables without it.
- Strengthened runner selection to require both the ICEBR runtime marker and the embedded `ICEBR-BUILD-ID` provenance marker; added a regression test proving an identity-only executable is rejected.
- Removed automatic discovery and migration to `vodka.exe` / `larp.exe`.
- Renamed Windows runtime, launcher, package, installer, and build identifiers to ICEBR.
- Updated Linux packaging and CI references to the ICEBR executable names.
- Added canonical path collision checks to keep ICEBR data/cache away from VODKA's known legacy state, the game directory, and the runtime directory.
- Made Play and shader preparation explicitly pass ICEBR's data directory to the runtime; shader preparation no longer silently falls back to legacy defaults.
- Removed the automatic NVIDIA driver-profile probe from normal gameplay. The profile operation remains an explicit user action.
- Hardened Windows PC checks and runtime startup: the NVIDIA shader-heap profile is no longer executed during automatic checks or automatically during D3D12 device creation. Its persistent, system-wide driver-profile write is available only through the explicit `icebr nvprofile` action with UAC; stale VODKA labels in GPU/profile checks were replaced with ICEBR.
- Blocked custom mods directories located inside a VODKA/LARP installation, preventing mod management from creating folders or toggling files in the known-good runtime. Updated mod-test fixtures to use executables carrying ICEBR identity and build markers.
- Added decision D-010: persistent Windows/driver changes are read-only during automatic checks and require a separate, clearly disclosed user action to apply.
- Confirmed the backup implementation has no automatic retention/pruning routine; backups are retained until the user manages them.
- Disabled the legacy publisher that pushed releases to the upstream VODKA mirror.
- Updated the README to state that ICEBR is still a development build and has no validated public release.

### Validation status

These are source-level changes only. The current editing environment has no Rust/Cargo toolchain or PowerShell, and no Windows build or gameplay test has been completed. Tests were added/updated but have not been executed here. Do not install this branch into the user's game/VODKA folders yet.

Immediate validation work:
1. Review the complete branch diff for accidental regressions and stale names.
2. Run `cargo fmt --check`, Rust tests, frontend checks, and `scripts/check.ps1` on Windows.
3. Verify the release script produces both ICEBR executables and the installer.
4. Test runner identity rejection, VODKA path collision rejection, and side-by-side state isolation using disposable folders.
5. Only then run the game and benchmark against the untouched VODKA installation.

## Not yet completed / not yet proven

- [ ] Full audit of launcher-to-runtime process launch and environment propagation.
- [ ] Confirm all writable paths are isolated, including settings, logs, shader cache, bindings, mods, and temporary files.
- [ ] Confirm the actual game executable discovery and launch flow remains intact.
- [ ] Execute the new runtime-provenance regression test on Windows; source change committed but not executed in this environment.
- [ ] Verify neither automatic PC checks nor D3D12 device creation writes the NVIDIA driver profile; verify the explicit `icebr nvprofile` action still works and is correctly associated with the ICEBR executable.
- [ ] Run mod-management tests on Windows, including the new VODKA-install directory rejection case.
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


## Latest implementation update — runtime state isolation

- The standalone `larp-core` fallback no longer writes to or reads from the legacy `%LOCALAPPDATA%\\larp` tree. Per-user fallback is now `%LOCALAPPDATA%\\icebr\\data` and `%LOCALAPPDATA%\\icebr\\cache`.
- Portable fallback uses dedicated `icebr-data` and `icebr-cache` folders beside the runtime, not generic `data` / `cache` folders that may belong to VODKA.
- Keyboard/mouse bindings fallback now resolves to the configured `LARP_DATA_DIR\\bindings.ini` or `%LOCALAPPDATA%\\icebr\\bindings.ini`; the legacy `larp\\bindings.ini` fallback was removed. An explicit `LARP_MNK_BINDINGS` override remains supported.
- Launcher process setup already supplies ICEBR's private data/cache paths for Play and shader preparation; Profile intentionally returns before game-state environment setup because it runs the separate NVIDIA profile command.
- Save backup implementation currently documents and tests that older backups remain present; automatic pruning is disabled.

Commits in this update:
- `bc706189812e223e7a2a549808f62abf1340c928` — isolate standalone runtime data/cache fallback.
- `77264a57322e4abce4e736f4bf231215c13a7e1c` and `2269d07a3eaa1007b232712c25e8625e88d53696` — align portable-path regression fixtures.
- `09d0187b6f1b73bcff7125ee8b2b4942a2a75971`, `68bb37cfd2b6601ef2d92a4361e5797dec1d6459`, `28e68acb9ed62734c321501268141fff5742062f` — isolate keyboard/mouse bindings fallback and update comments.

These are source-level reviews and edits only. No Rust tests, Windows build, launcher execution, or game benchmark has been run. Remaining path audit still needs to cover settings, logs, temporary files, all mod paths, and every runtime write path.

- The runtime keyboard/mouse module no longer falls back to `%LOCALAPPDATA%\\larp\\bindings.ini`; it uses the ICEBR data directory or `%LOCALAPPDATA%\\icebr\\bindings.ini`. Explicit custom bindings remain supported.
- Removed the obsolete Tauri `import_saves` command and its registration. The frontend uses only the preview/confirmation-based `preview_save_import` + `import_save_slots` flow. The internal legacy helper remains for existing unit coverage but is no longer exposed as a frontend command.
- Relevant commits: `68bb37cfd2b6601ef2d92a4361e5797dec1d6459`, `28e68acb9ed62734c321501268141fff5742062f`, `9805bbdac9f97b014951d0cc864275cbf042bee1`, `f21f448560c6cefc71da270ce3dd9f5cd08cfbc3`.

## Windows executable build pipeline

- Extended `.github/workflows/check.yml` to run the actual portable Windows x64 release packager after the runtime/launcher test suite.
- CI invokes `scripts/build-release.ps1 -SkipInstaller`: it builds both executables from the checked-out commit, embeds and verifies a shared ICEBR build ID, stages the shader replacements, creates `dist/icebr-win64.zip`, and writes `dist/SHA256SUMS.txt`.
- The resulting package and checksum file are uploaded as a 14-day Actions artifact named `icebr-win64-<commit>`.
- Workflow timeout raised to 90 minutes to allow the optimized release link and shader compilation.
- This pipeline has been committed but no Actions run has yet been observed for the latest commit. A green run is required before calling the generated package build-validated. It still does not prove game launch, save compatibility, or frame-generation behavior.
- Commit: `3ff952da7608ee93306a2396e6c47244a69e0b03`.

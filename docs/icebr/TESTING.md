# ICEBR — Testing and Validation Plan

## Test philosophy

A successful compile is necessary but does not prove correct game launch, safe data isolation, or improved performance. Keep static checks, automated tests, Windows integration tests, and in-game benchmarks as separate evidence categories.

## 1. Static/source review

- [ ] Review all changed files against the pinned upstream baseline.
- [ ] Check Rust formatting.
- [ ] Check frontend formatting/types/lint.
- [ ] Search for leftover VODKA product identifiers, paths, portable markers, environment variables, update endpoints and package names.
- [ ] Search for all reads/writes of settings, data, cache, logs, bindings, mods, saves and temporary files.
- [ ] Confirm no secrets, proprietary game assets, save files, or generated user data entered the repository.
- [ ] Check dependency and license changes.

Record exact commands, commit SHA, tool versions, output, and exit code.

## 2. Automated checks

Run the repository's documented checks, not guessed commands. Inspect package scripts, Cargo workspace configuration and existing CI first.

Minimum expected coverage:

- Rust formatting and compilation.
- Rust unit tests.
- Frontend type-check and production build.
- Windows x64 build/package.
- Tests for path resolution and portable marker behavior.
- Tests for bindings default path and explicit custom path.
- Tests for runtime environment construction.
- Tests proving ICEBR defaults do not resolve into VODKA data/cache directories.

A test that only asserts a string constant is not enough to prove end-to-end isolation.

## 3. Windows integration checks

Use disposable directories and a test Windows profile where possible. Do not use the user's only save or production cache.

- [ ] ICEBR installed mode starts.
- [ ] ICEBR portable mode starts only with the ICEBR portable marker.
- [ ] VODKA portable marker is not mistaken for ICEBR marker.
- [ ] ICEBR data/cache/settings/bindings/logs resolve to ICEBR-owned paths.
- [ ] Runtime process receives the correct path variables.
- [ ] Runtime and launcher logs are written to expected locations.
- [ ] Missing runtime/dependency produces a clear error and no partial destructive cleanup.
- [ ] Invalid settings are rejected or safely defaulted.
- [ ] Launcher closes cleanly and reports process exit status.
- [ ] VODKA remains launchable and its state is unchanged.
- [ ] No automatic save import or rewrite occurs.

Capture before/after directory listings and relevant logs as evidence.

## 4. Game launch validation

Only after integration checks pass:

- [ ] Launch using the supported runtime path.
- [ ] Confirm correct game executable and working directory.
- [ ] Confirm no game installation files were modified.
- [ ] Confirm settings read by the runtime match the selected UI values.
- [ ] Confirm save list and current progress are unchanged.
- [ ] Exit normally and confirm logs/exit status.
- [ ] Repeat launch to detect first-run-only behavior.

## 5. Performance and visual regression

Follow [benchmark-protocol.md](benchmark-protocol.md). Compare VODKA and ICEBR with identical conditions and at least three runs per configuration.

Required comparisons:

- Native rendered FPS with FG off.
- 2x FG displayed FPS, while retaining native FPS and frame-time metrics.
- 3x FG only as an optional test after 2x is stable.
- Frame-time percentiles and hitch count/duration.
- VRAM and system RAM pressure.
- CPU per-core load and GPU utilization.
- Visual artifacts and input response.

Do not treat a monitoring overlay's displayed FPS as native FPS when frame generation is enabled.

## 6. Evidence record

For each validation, record:

- Commit SHA and build identifier.
- Windows build and driver version.
- Exact command/steps.
- Test machine and configuration.
- Result: PASS / FAIL / BLOCKED / NOT RUN.
- Raw logs, test output or capture file location.
- Known limitations and follow-up issue.

Never mark a test PASS based only on code inspection if it requires executing the program.

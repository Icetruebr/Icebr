# ICEBR — Architecture and Isolation Boundaries

## 1. Product shape

ICEBR is intended to be a Windows desktop launcher and runtime fork for GTA VI, derived from VODKA v0.7.3. It is not a replacement game, game-content distribution, or a cosmetic UI mockup. Its value depends on preserving the real upstream launch/runtime pipeline while adding independently controlled configuration, diagnostics, and carefully validated optimization profiles.

## 2. Architectural layers

The following is the intended model. Confirm every boundary against source before implementation; this document is not proof that each layer is already isolated.

1. **Launcher UI (Tauri frontend)** — game path selection, hardware summary, settings presentation, launch controls, diagnostics and status.
2. **Launcher backend (Rust/Tauri)** — configuration validation, path resolution, process creation, environment construction, backup/import orchestration, and logging.
3. **Runtime executable** — performs the compatibility/runtime work. Keep its existing command-line contract unless source inspection proves a safe change.
4. **Game installation** — user-provided game files. Treat as read-only; do not patch, replace, redistribute, or delete game content.
5. **Writable ICEBR state** — settings, bindings, logs, runtime data and caches. Must be independently located and must not silently fall back to VODKA's writable state.
6. **External dependencies** — graphics/runtime components and redistributables. Pin versions, verify provenance and licenses, and do not redistribute proprietary binaries without authorization.

## 3. Isolation contract

ICEBR must have a unique application identity and independent writable state. The intended state categories are:

| State | ICEBR requirement |
| --- | --- |
| Launcher identity | Unique ICEBR product name and Tauri identifier |
| Portable marker | ICEBR-specific marker; no accidental VODKA portable detection |
| Settings | ICEBR-owned settings path |
| Key bindings | ICEBR-owned default path; explicit user-selected file behavior documented |
| Data directory | ICEBR-owned path |
| Cache directory | ICEBR-owned path |
| Logs and crash reports | ICEBR-owned path or explicitly documented runtime location |
| Shader/pipeline cache | ICEBR-owned path where runtime permits |
| Mods and shader replacements | Explicitly selected and validated; no implicit VODKA directory reuse |
| Saves | No automatic migration; preserve existing VODKA saves and use explicit, backed-up copy-only import |
| Game files | Read-only; never alter or redistribute |

### Critical environment-variable boundary

The launcher may expose ICEBR-named configuration variables, but the runtime may still expect upstream variable names such as `LARP_DATA_DIR` and `LARP_CACHE_DIR`. Inspect the complete process creation path and runtime environment reads. The launcher should own the user-facing ICEBR configuration while passing the exact compatible variables required by the runtime. Do not simply rename variables on one side and assume isolation works.

Also inspect whether runtime subprocesses inherit or overwrite environment variables, and whether paths are canonicalized before process creation.

## 4. Launch contract

The original VODKA game-launch flow must remain intact unless a verified defect requires a change.

Audit and document:

- Which executable is started (launcher vs runtime).
- Exact command-line arguments and working directory.
- How the game executable path is passed.
- How environment variables are assembled and inherited.
- How stdout/stderr and exit status are handled.
- Whether launch is synchronous, detached, or monitored.
- How runtime dependencies are downloaded/located and verified.
- How settings are serialized and consumed.
- What happens when the game path, runtime, or dependency is missing.

Do not change the target game executable name based on guesswork. The current upstream source records `game_scarlett_master.exe`; verify that constant and its call sites before changing anything.

## 5. Graphics and frame-generation controls

Only expose controls that the exact runtime build supports and whose configuration path is confirmed.

- Distinguish native rendered FPS from generated/displayed FPS.
- Treat 2x as the initial preferred profile and 3x as an optional experiment.
- Do not assume that a setting in the frontend is consumed by the runtime.
- Do not fabricate support for a DLSS preset, frame generator, Reflex mode, or MFG feature.
- Keep the existing NVIDIA native frame-generation path distinct from legacy MFG-unlocker behavior for older GPU generations.
- Avoid binary patching protected game assets or bypassing access controls.
- Any tuning control must state its effect, supported range, default, validation status, and rollback behavior.

## 6. Performance engineering principles

The target has 8 GB VRAM and 16 GB system RAM. Monitor memory pressure and frame-time behavior before increasing resource budgets. A high CPU load with GPU utilization below full load may indicate a CPU-side bottleneck, but a single monitoring snapshot is not enough to diagnose it. Use per-core load, clocks, frame-time traces, VRAM residency and repeatable scenes.

Do not make broad scheduler, thread-pool, memory-budget, shader-cache or pipeline changes without profiling and an isolated test. Optimize one variable at a time.

## 7. Packaging and update model

- Development builds must not invoke the upstream self-updater accidentally.
- Do not publish an ICEBR update endpoint or release feed until release signing, artifact provenance, rollback, and update behavior are implemented.
- Package names and archive names must not imply that an ICEBR archive is already a valid runtime distribution.
- Keep third-party notices and GPL obligations.
- Do not bundle game content or proprietary dependencies unless redistribution is explicitly permitted.
- Test install, first launch, restart, upgrade, uninstall behavior, and side-by-side coexistence on a disposable Windows profile.

## 8. Required architecture evidence

Before declaring isolation complete, add an architecture audit with exact source references for:

- Path resolver and defaults.
- Settings file path.
- Binding path resolution.
- Process spawn and environment forwarding.
- Runtime environment-variable reads.
- Save backup/import path.
- Shader/cache path.
- Dependency acquisition and verification.
- Installer/uninstaller behavior.

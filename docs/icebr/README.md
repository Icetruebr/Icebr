# ICEBR — GTA VI Performance Fork

ICEBR is a hardware-targeted development fork based on VODKA v0.7.3.

## Immutable upstream baseline

- Upstream: https://github.com/skuza-oss/vodka
- Release: v0.7.3
- Baseline commit: 8ae22b02f19c15bf0da60a8f0d4fb076004e88f7
- Development branch: `gta6-optimization`

The upstream baseline is retained unchanged. ICEBR-specific work is added in isolated modules and documented commits.

## Target system

- GPU: NVIDIA GeForce RTX 5060 Ti 8 GB
- CPU: AMD Ryzen 7 5700G (8 cores / 16 threads)
- RAM: 16 GB
- Preferred output: 1920x1080
- Preferred upscaling: DLSS Quality when the runtime and title support it
- Frame generation: 2x default; 3x optional and only when supported by the installed runtime
- Primary objective: improve native frame time consistency before increasing generated-frame multiplier.

## Engineering rules

1. Never claim a performance gain without repeatable measurements on the target system.
2. Keep native rendered FPS, displayed FPS, frame time and input latency as separate metrics.
3. Do not force undocumented game settings or assume that a setting is supported by the title.
4. Do not bundle proprietary game files, NVIDIA runtime DLLs, or other third-party binaries without redistribution rights.
5. Preserve upstream license notices and comply with GPL-3.0-or-later and each dependency's license.
6. Every tuning change must be reversible and have a documented default.
7. Do not change scheduler, memory, shader-cache or frame-generation internals until the v0.7.3 implementation and configuration paths have been audited.
8. Keep VODKA installed as the known-good comparison runtime. ICEBR must not modify its saves, settings, or caches.

## Project documents

- [Benchmark protocol](benchmark-protocol.md) — controlled VODKA vs ICEBR comparisons, frame-time and stability gates.
- [Save safety policy](save-safety.md) — backup, isolation, migration and rollback requirements.
- [Target hardware profile](hardware-profile.toml) — conservative preferences for the target PC.

## Initial work phases

- [x] Phase 0: baseline pinning, repository audit and project safeguards.
- [ ] Phase 1: hardware profile and read-only diagnostics.
- [ ] Phase 2: benchmark capture and repeatable A/B testing.
- [ ] Phase 3: conservative profile controls for supported runtime settings.
- [ ] Phase 4: launcher integration and runtime status reporting.
- [ ] Phase 5: in-game overlay integration only through supported interfaces.
- [ ] Phase 6: measured tuning, regression testing and release packaging.

## Current status

The initial ICEBR work establishes benchmark and save-safety policy plus the first launcher-isolation changes: a distinct Windows application identity, ICEBR-specific writable data/cache paths, private default key bindings, and no inherited VODKA self-update path. The game launch/runtime behavior, graphics settings, and frame-generation implementation have not yet been forked or changed. No ICEBR binary has been built or tested yet; the isolation changes are under review in draft PR #1.

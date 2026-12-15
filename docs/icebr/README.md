# ICEBR — GTA VI Performance Fork

ICEBR is a hardware-targeted development fork based on VODKA v0.7.3.

## Immutable upstream baseline

- Upstream: https://github.com/skuza-oss/vodka
- Release: v0.7.3
- Baseline commit: 8ae22b02f19c15bf0da60a8f0d4fb076004e88f7
- Development branch: `gta6-optimization`

The upstream baseline is retained unchanged. ICEBR-specific work is added in isolated modules and documented commits.

## Start here

- [Project status](PROJECT_STATUS.md) — canonical current state, verified work, unknowns and immediate next actions.
- [Architecture](ARCHITECTURE.md) — launcher/runtime boundaries, writable-state isolation and graphics-control principles.
- [Roadmap](ROADMAP.md) — staged implementation plan with explicit exit gates.
- [Decision log](DECISIONS.md) — durable product and engineering decisions.
- [Testing plan](TESTING.md) — static, automated, Windows integration and in-game validation.
- [Benchmark protocol](benchmark-protocol.md) — controlled VODKA vs ICEBR comparisons, frame-time and stability gates.
- [Save safety policy](save-safety.md) — backup, isolation, migration and rollback requirements.
- [Target hardware profile](hardware-profile.toml) — conservative preferences for the target PC.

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

## Current status

The initial ICEBR work establishes benchmark and save-safety policy plus the first launcher-isolation changes: a distinct Windows application identity, ICEBR-specific writable data/cache paths, private default key bindings, and no inherited VODKA self-update path. These source changes still require review and validation. The game launch/runtime behavior, graphics settings, and frame-generation implementation have not yet been forked or independently validated. No ICEBR binary has been built or tested yet; the isolation changes are under review in draft PR #1.

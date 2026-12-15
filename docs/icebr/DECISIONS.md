# ICEBR — Decision Log

This file records durable decisions. Revisit a decision only with evidence and document the reason for changing it.

## D-001 — Fork VODKA v0.7.3

**Status:** Accepted  
**Decision:** Base ICEBR on the VODKA v0.7.3 source baseline, pinned at `8ae22b02f19c15bf0da60a8f0d4fb076004e88f7`.  
**Reason:** Preserve the existing real launcher/runtime architecture rather than creating a nonfunctional UI shell.  
**Consequence:** Keep upstream attribution, notices and GPL-3.0-or-later obligations.

## D-002 — ICEBR is a real launcher/runtime project

**Status:** Accepted  
**Decision:** The product must launch the game through the supported runtime and manage only settings/features that are genuinely implemented.  
**Reason:** A mock launcher or cosmetic settings screen does not meet the project requirement.  
**Consequence:** Frontend controls require verified backend/runtime wiring and tests.

## D-003 — Preserve VODKA as the known-good installation

**Status:** Accepted  
**Decision:** Do not uninstall, overwrite, or repurpose the user's VODKA installation during development.  
**Reason:** The user has ongoing game progress and needs a reliable fallback.  
**Consequence:** ICEBR state is isolated; no automatic save migration.

## D-004 — Separate ICEBR writable state

**Status:** Accepted  
**Decision:** ICEBR must use its own application identity and independent data/cache/settings/bindings/logs wherever supported.  
**Reason:** Prevent configuration/cache collisions and protect VODKA data.  
**Consequence:** Audit both launcher-side path resolution and runtime-side environment-variable consumption. A renamed launcher variable alone is not sufficient.

## D-005 — 2x frame generation is the initial preferred target

**Status:** Accepted  
**Decision:** Use 2x as the primary FG test target; 3x remains optional; exclude 4x from the initial profile.  
**Reason:** The user prioritizes responsiveness and stable image quality rather than maximum generated FPS.  
**Consequence:** Do not force a multiplier if the installed runtime/hardware path does not support it.

## D-006 — Stability-first optimization

**Status:** Accepted  
**Decision:** Judge changes by frame-time consistency, 1% lows, hitches, latency, image quality and stability—not average/displayed FPS alone.  
**Reason:** Generated FPS can obscure poor native frame delivery and uneven pacing.  
**Consequence:** Every performance change must use the benchmark protocol and be reversible.

## D-007 — No unsupported game/runtime modifications

**Status:** Accepted  
**Decision:** Do not bypass DRM/access controls, patch protected game assets, or distribute proprietary game content/dependencies without rights.  
**Reason:** Keep the project maintainable, lawful and reproducible.  
**Consequence:** Use supported configuration and documented runtime interfaces.

## D-008 — Claude initial review is read-only

**Status:** Accepted  
**Decision:** Claude may independently audit the source and current diff, but should not commit changes during the first review.  
**Reason:** Avoid simultaneous edits and conflicting commits while identifying architectural risks.  
**Consequence:** Consolidate review findings in issues or this decision log before implementation.

## D-009 — No performance claims before controlled tests

**Status:** Accepted  
**Decision:** Do not label ICEBR faster or more optimized until repeatable target-machine A/B testing passes the stability gates.  
**Reason:** No ICEBR build or gameplay benchmark has yet been validated.  
**Consequence:** Report observations, hypotheses and measured results separately.


## D-010 — Persistent Windows/driver changes require explicit user action

**Status:** Accepted  
**Decision:** Automatic PC checks must not write to the NVIDIA driver profile database, Windows pagefile configuration, GPU preference registry, or other persistent system-wide settings.  
**Reason:** These changes outlive ICEBR and may require administrator privileges or a restart; silently applying them during startup is not acceptable.  
**Consequence:** Checks may read and report status. Applying a change must be a separate, clearly labeled user action with the required UAC/restart disclosure. The NVIDIA shader-heap profile remains available only through its explicit action.

# ICEBR benchmark protocol

This protocol defines the VODKA baseline and every ICEBR A/B comparison. It is intentionally conservative: a higher displayed FPS number is not enough to declare a win.

## 1. Test integrity

- Keep the existing VODKA installation intact while ICEBR is being developed.
- Never point ICEBR at VODKA's writable save, settings, or cache directories during experiments.
- Use a separate ICEBR data/cache directory and a separate game-install path only when the title/runtime supports it safely.
- Do not test with the only copy of a save. Back up through VODKA's own backup function before any migration or save-related experiment.
- Do not change multiple performance variables in one comparison.
- Record exact executable version, commit, driver version, Windows build, settings, resolution, scene, and cache state.
- Do not publish or compare results from different scenes as if they were an A/B run.

## 2. Target-machine profile

- GPU: NVIDIA GeForce RTX 5060 Ti 8 GB
- CPU: AMD Ryzen 7 5700G, 8 cores / 16 threads
- RAM: 16 GB
- OS: Windows 11
- Output: 1920 x 1080
- Upscaler target: DLSS Quality, if supported by the exact build
- Frame generation: Off for native baseline; 2x as the primary generated-frame test; 3x optional; 4x excluded from the initial target profile.

## 3. Capture conditions

For every run, record:

1. Native rendered FPS (not generated/displayed FPS).
2. Displayed FPS and frame-generation multiplier, when enabled.
3. Frame-time trace in milliseconds.
4. Average/median FPS, 1% low and 0.1% low when the capture tool supports them.
5. GPU utilization, clock, temperature, power and dedicated VRAM use.
6. CPU total utilization and per-core utilization/clocks when available.
7. System RAM use and available/committed memory.
8. Input latency, only when a reliable measurement method is available.
9. Hitch count and hitch duration, plus whether FG paused or reset.
10. Visual defects: ghosting, disocclusion, flicker, texture pop-in, missing assets, crashes.

Use the same monitoring/capture tool and sampling settings for both runtimes. Preserve raw logs or CSV traces; screenshots alone are not enough for frame-time analysis.

## 4. Run matrix

Run each configuration at least three times after the same warm-up procedure. Report the median across runs and keep individual runs.

| Test | Runtime | Upscaler | FG | Cache |
| --- | --- | --- | --- | --- |
| A | VODKA baseline | DLSS Quality | Off | Warm |
| B | ICEBR candidate | Same as A | Off | Warm |
| C | VODKA baseline | DLSS Quality | 2x | Warm |
| D | ICEBR candidate | Same as C | 2x | Warm |
| E | VODKA baseline | DLSS Quality | 3x | Warm |
| F | ICEBR candidate | Same as E | 3x | Warm |

Cold-cache tests are a separate experiment. Do not clear or alter the user's only production cache merely to create a cold-cache run. Use a disposable test cache if the runtime supports it.

## 5. Scene consistency

Use a repeatable route or scene that can be reproduced without risking story progress. Avoid missions, checkpoints, or one-time sequences. Keep camera direction, player position, weather/time where controllable, and route duration as consistent as possible.

If a route cannot be repeated exactly, mark the result as observational rather than a strict A/B benchmark.

## 6. Stability-first acceptance gates

An ICEBR change is not accepted solely because average FPS increases.

- No new crashes, device removals, save corruption, or missing assets.
- No increase in recurring hitch frequency or severity.
- Frame-time consistency and 1% lows must not regress materially.
- VRAM/RAM pressure must not become worse enough to cause paging, asset churn, or stutter.
- FG must remain visually stable and responsive; generated FPS is always reported separately from native FPS.
- Revert any change that improves peak FPS while worsening traversal stutter or input response.

A candidate is considered better only when repeated tests show a meaningful improvement without violating these stability gates.

## 7. Result record template

Create one record per run with:

- Date/time:
- Runtime version / commit:
- Driver / Windows build:
- Scene and route:
- Resolution / graphics preset:
- Upscaler / FG:
- Cache state:
- Native FPS (average / median):
- Displayed FPS:
- 1% low / 0.1% low:
- Frame-time p50 / p95 / p99:
- Hitches (count and duration):
- Peak VRAM / system RAM:
- CPU and GPU utilization:
- Latency measurement and method:
- Visual defects / notes:
- Raw trace or log location:

## 8. Initial baseline status

No benchmark values are certified by this document. The user's previously observed 20–25 native FPS and 45–60 displayed FPS with 2x FG are preliminary observations, not a controlled benchmark. The first task is to capture repeatable VODKA runs before changing runtime behavior.

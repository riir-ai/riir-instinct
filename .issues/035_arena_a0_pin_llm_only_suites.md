# Issue 035 — the arena's A0 identity pin has no shape for LLM-only (corpus-optional) suites: typed N/A vs a laya leg

**Status:** OPEN — filed 2026-12-17 by katgpt-rs-78@amo from riir-reflex issue 143 T7 (the sq suites' first scored run, reflex Bench 214). Unclaimed; the decision is the arena lane's.

## The gap

- `pin_a0_identity` (`src/bin/arena.rs:2125`, called at :496 unless `--skip-pin-a0`) pins arena A0 == reflex `run()` == the published site row. A0 is the **modelless seat posture**.
- The reflex sq suites (`sq_command_safety` … `sq_tool_guardrails`, 8 rows, `modelless_lane: false, cal_cap: 0, named_only: true`) are **corpus-optional**: reflex's modelless lane SKIPS them by construction (no lawful train pool, reflex issue 114 T3). Only LLM lanes answer (laya `english`: reflex Bench 214, acc 0.43–0.86, det ✓).
- The arena's `SUITES` (`arena.rs:64-85`) does not carry them, and `--suite sq_x` dies `unknown suite` (:450). So reflex 143 T7's "A0 identity pin on the new suites" cannot be run as written — there is no modelless A0 to pin.

## Decision needed (one of)

- [ ] **(a) typed N/A (recommended — smallest, honest):** the arena learns the corpus-optional class from the reflex registry row (`modelless_lane: false`) and reports `A0: N/A (LLM-only suite)` loudly instead of `unknown suite`; the identity claim for these suites is reflex-side only (harness `run()` determinism ✓ + Bench 214's golden acc column). No new compute.
- [ ] **(b) a laya leg:** extend the pin with an LLM-lane identity (arena laya seat == reflex laya `run()` == published laya row) behind the existing `laya-face` feature — only worth it if the arena is meant to seat LLM-only suites in its fusion bench (it currently fuses reflex+instinct over modelless suites, where an LLM-only suite has no hybrid to measure).

Verdict lean (katgpt-rs-78, recorded, not binding on the lane): **(a)** — (b) builds a parallel identity path for suites the arena has no fusion arm for.

## Refs

- reflex `.issues/143` (T7), reflex `.benchmarks/214_sq_suite_birth.md` (the golden rows), reflex registry `src/harness/` sq rows.
- Precedent for a recorded `--skip-pin-a0` read: `.benchmarks/0051_families_wide_eval/README.md`.

Session: katgpt-rs-78@amo, 1797530000

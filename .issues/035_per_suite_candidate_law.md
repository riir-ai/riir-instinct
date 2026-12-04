# Issue 035 — the per-suite candidate law + the banking77-only SkipGram trial

**Status:** IN PROGRESS — lease held; battery protocol pinned; verdict pending run
**Claimed:** riir-instinct@amo (this lane; the twinarm referee + arena data are local) — leased 2026-12-04, expires 2026-12-05
**Origin:** the 034 closure's pre-registered re-open shape ("a banking77-only skip-gram candidate needs its OWN winner-law battery (a per-suite candidate law — a new issue, never this one)", HISTORY 2026-12-02); provenance katgpt-rs Research 702 (GAIN, pushed @ 982eed9c6). Claude verdict round 1: REVISE → this filing implements every revise bullet; round 2 pending on the revised text.

## The law (what files under it)

A per-suite candidacy may win the seat of ONE suite iff BOTH hold on that suite's frozen label-stratified test read (the same protocol as the 034 battery: one read per suite, after both arms train, δ = max(1.0pp, 2.5·SE)):

- **Win bar:** paired lb_bonf = mean − z(1 − 0.05/k)·se > 0, where k = the number of suites the election scan that surfaced the candidate actually read (banking77's election was 034's 7-suite scan ⇒ k = 7, z = 2.4510692694864), unless the candidacy was pre-registered BEFORE its suite's read — pre-registered candidacies keep the plain LB95 bar.
- **Regression band (trial-ends):** the candidate below the incumbent − δ on its own suite ends the trial as FAIL; other suites are NEVER read (their incumbents are untouched by construction).

Eligibility rule (the anti-fishing gate): every fleet-wide failure becomes a per-suite seat ONLY through this law's two doors — pre-registration before the read, or the multiplicity payment. One candidate, one suite, one read: a FAILED candidacy is dead and may not re-enter on the same read (a re-entry needs a NEW pre-registered read and pays nothing less).

## Pre-registered falsifiers

- **F1 (this trial):** banking77's candidacy was selected AFTER the 034 scan (banking77 was the one promoter of 7 read suites — ONE candidate per suite, so multiplicity = k = 7 suites, not candidates × suites; cited: HISTORY 2026-12-02, the 034 closure: "all 7 seated suites, ONE frozen label-stratified test read each") ⇒ it pays the Bonferroni bar. **Z convention:** `paired_lb95`'s Z95 = 1.959963984540054 is the TWO-sided 95% quantile, so 034's lb95 face is the conservative one-sided read of a two-sided bound; the matching Bonferroni payment is the two-sided quantile at α/k: z = Φ⁻¹(1 − 0.05/(2·7)) = Φ⁻¹(1 − 0.05/14) = 2.694795757509066 (NOT the one-sided 2.451) — conservative. From 034's row (mean +0.0741, lb95 +0.0598 ⇒ se ≈ 0.0087 under Z95): lb_bonf ≈ 0.0741 − 2.6948×0.0087 ≈ +0.0506 — plausibly passes, but it is NOT the 034 read: the deterministic re-train reproduces the read and the adjusted bound decides. FAIL ⇒ the seat stays and the candidacy dies.
- **F2 (serve gates, measured on the CANDIDATE'S DECISION PATH — the arm that would answer banking77 questions if the seat moved; the served A0/A1 posture itself does not change this trial):** pre-registration basis = Bench 012's banking77 single test read, specialist-decision rows (A1 = the specialist decision path: p50 6 µs / p99 20 µs). Gates: (a) the candidate's decision p50 ≤ 6 µs + 3 µs AND p99 ≤ 20 µs × 1.10 = 22 µs — the +3 µs headroom is 50% of A1's p50 DELIBERATELY: the SkipGram bag builds a strictly larger bag than Presence (skip pairs add members), and 9 µs p50 is still 70× below the escalated-hybrid p50 (386 µs) and 77× below A0's — the gate protects the bag-build cost class, not a razor margin; (b) the seated artifact ≤ 1.05× the incumbent artifact's bytes; (c) `cargo test -p riir-instinct --test serve_gates` green; (d) an arena regression beyond δ (paired LB95 ≤ −δ) demotes back. Miss any ⇒ no seat.
- **F3 (one-shot):** suite-dedicated artifacts only — one candidate artifact per suite; reusing a candidate artifact across >1 suite voids the trial; a failed candidacy never re-enters under the same read.

## Task list

- [ ] File the law + falsifiers (this document — **landed in `riir-instinct/.issues/` BEFORE the run** so the pre-registration is durable) and pin the battery protocol (`examples/plan035_battery.rs`, staged at `.plans/i035/plan035_battery.rs` pending the clean worktree) with its PairedDiff + z-convention unit tests (`cargo test --example plan035_battery` runs before the trial — `cargo run --example` never executes tests).
- [ ] Clean-worktree run at 43841b4 (+ this example): `cargo run --release --features plan503_gdn_lm --example plan035_battery -- --datasets ../riir-reflex/.raw/datasets`, `CARGO_TARGET_DIR=/tmp/i035` — verdict recorded here.
- On PASS: F2 serve gates (the candidate's DECISION-path latency faces + serve_gates tests + artifact-size face), then the seat via the T1 seam + the seat registry; benchmark + boundary check-ups.
- [ ] On FAIL: record the death, no seat, close.
- [ ] Close-out: HISTORY entry (issue file removed, noise-reduction law), research 702 status cross-ref in katgpt-rs (own hunk only — m3 agents are active in that repo), commit+push develop (my files only; the 16 dirty clippy-WIP files are NOT mine and stay untouched), worktree + /tmp/i035 teardown.

## Notes

- **PASS gate primacy:** `lb_bonf > 0` is THE gate; the δ regression band cannot fire before the bound already failed (δ ≥ 1pp ⇒ a band breach implies lb_bonf far below 0). The example keeps the band branch as explicit dead-code documentation of the law's statement.
- The dirty develop tree (16 files, mechanical clippy/rustfmt WIP from Dec 2, gate unfinished, not mine) is why the run happens in a detached worktree at 43841b4. The example lands on develop only with the close-out commit.
- The example's test module pins the `stats::PairedDiff` known values (se = √(2/3)/2, bounds = mean ∓ Z95·se) and the z-family relation (Z_BONF = Φ⁻¹(1 − 0.05/14) vs Z95 = Φ⁻¹(1 − 0.025)) against high-precision reference consts — the drift guard, not an approximation.
- The reviewer's read of "LB95 +0.0598" as roughly "2.45σ above 0" was directionally right; with the two-sided family the multiplier is 2.6948 (the seat-vs-serve confusion in my earlier draft is fixed in F2).

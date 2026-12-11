// Issue 035 — the per-suite candidate law's first trial: banking77-only,
// incumbent = the re-trained Presence NBSVM v2 lane, candidate = Arm-A
// SkipGram, scored on the SAME frozen label-stratified test read the 034
// battery used (protocol unchanged) under the MULTIPLICITY-ADJUSTED bar:
//
//   lb_bonf = mean − z(1 − 0.05/k)·se > 0,  k = 7 (the suites the 034
//   election scan read), z = 2.451_069_269_486_398_5
//   δ = max(1.0pp, 2.5·SE)  — 034's regression band, unchanged.
//
// F1 (pre-registered): PASS seats (per-suite law), FAIL (lb_bonf ≤ 0 or
// candidate below incumbent − δ on its own suite) demotes — the incumbent
// keeps the seat and the candidacy is DEAD (F3's one-shot rule: this
// exact candidacy may never re-enter under the same read; a new
// candidacy needs a NEW pre-registered read).
//
// Eligibility (the 035 law): a per-suite candidacy is legal only if it
// was pre-registered BEFORE its suite's read, or it pays the Bonferroni
// multiplicity penalty over the election scan's k. banking77's
// candidacy was selected AFTER the 034 scan (k = 7) — it pays.
//
// Run (from a clean worktree — the battery must build at 43841b4 + this
// example, never on the dirty develop tree):
//   cargo run --release --features plan503_gdn_lm --example plan035_battery -- \
//       --datasets ../riir-reflex/.raw/datasets
//
// THE LAW (issue 035): a per-suite candidacy is legal only if it was
// pre-registered BEFORE its suite's read (plain LB95 bar), or it pays the
// Bonferroni multiplicity penalty over the election scan's k — this one
// pays (k = 7, z = 2.451). One candidate, one suite, one read: a FAILED
// candidacy is DEAD and may not re-enter under the same read; a re-entry
// needs a NEW pre-registered read. The trial ends if the candidate fails
// δ or the bound on its own suite; other suites are NEVER read (their
// incumbents are untouched by construction).
//
// Z CONVENTION: `paired_lb95`'s Z95 = 1.959963984540054 is the TWO-sided
// 95% normal quantile, so 034's promotion face (lb95 > 0) is the
// conservative one-sided read of a two-sided bound. The matching
// Bonferroni payment for k elections at family α = 0.05 against a
// TWO-sided Z95 is a TWO-sided bound at α/k, i.e. z = Φ⁻¹(1 − 0.05/(2k))
// = Φ⁻¹(1 − 0.05/14) = 2.694_8 (NOT the one-sided 2.451) — conservative,
// and pinned by `z_bonf_is_bonferroni_over_two_sided_z95` below.
use riir_instinct::instinct_nbsvm::{
    NbsvmConfig, NbsvmRun, load_suite_split, paired_lb95, train_nbsvm,
};
use riir_instinct::instinct_specialist::{
    ArmAConfig, SuiteRow, stratified_holdout, train_arm_a_conv,
};
use riir_instinct::specialist::BagConvention;

use std::path::PathBuf;

/// Bonferroni z over k = 7 elections against the TWO-sided Z95 family:
/// z = Φ⁻¹(1 − 0.05/(2k)) = Φ⁻¹(1 − 0.05/14) = 2.694_795_757_509_065_5
/// (the two-sided bound whose one-sided upper face matches Z95's
/// convention). Pinned as a const — the bar is part of the
/// pre-registration, not a knob. k = 7 is the 034 election scan's suite
/// count — the battery's default `--suites` list (ag_news, emotion,
/// sst5, massive_intent_en, xnli_en, prompt_injections, banking77 — ONE
/// candidate per suite, so multiplicity = suites, not candidates ×
/// suites; cited: HISTORY 2026-12-02, the 034 closure's "all 7 seated
/// suites, ONE frozen label-stratified test read each").
const K_ELECTION: usize = 7;
const Z_BONF: f64 = 2.694_795_757_509_066;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let datasets = args
        .iter()
        .position(|a| a == "--datasets")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("../riir-reflex/.raw/datasets"));
    let suite = "banking77";

    eprintln!(
        "battery035[{suite}]: incumbent = presence-nbsvm (re-trained), candidate = Arm-A SkipGram"
    );
    eprintln!(
        "battery035: bar = lb_bonf(mean − z(1−0.05/{K_ELECTION})·se) > 0 with z = {Z_BONF:.4}, δ = max(1.0pp, 2.5·SE)"
    );

    // Train + test rows (the test split read ONCE — the frozen read; the
    // SAME split law the 034 battery used).
    let train_rows = match load_suite_split(&datasets, suite, "train") {
        Ok(r) => r,
        Err(e) => {
            eprintln!("battery035[{suite}]: train load failed: {e} — REFUSED (never a crash)");
            std::process::exit(2);
        }
    };
    let test_rows = match load_suite_split(&datasets, suite, "test") {
        Ok(r) => r,
        Err(e) => {
            eprintln!("battery035[{suite}]: test load failed: {e} — REFUSED");
            std::process::exit(2);
        }
    };

    // The label universe (the trainer's own law).
    let mut labels: Vec<String> = Vec::new();
    for r in &train_rows {
        if !labels.contains(&r.label) {
            labels.push(r.label.clone());
        }
    }

    // The label-stratified split (the incumbent law): the holdout is the
    // model-selection slice; the FROZEN read is the test split.
    let (holdout_idx, train_idx) =
        stratified_holdout(&train_rows, (train_rows.len() / 10).max(labels.len() * 4));

    // banking77's pair: incumbent = the Presence NBSVM v2 lane re-trained
    // (its own deterministic trainer); candidate = Arm-A SkipGram.
    let ncfg = NbsvmConfig::default();
    let incumbent = match train_nbsvm(&train_rows, &labels, &train_idx, &holdout_idx, &ncfg) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("battery035[{suite}]: nbsvm training failed: {e} — REFUSED");
            std::process::exit(2);
        }
    };
    let incumbent_ok = nbsvm_score(&incumbent, &test_rows);
    let cfg = ArmAConfig::default();
    let candidate = match train_arm_a_conv(
        &train_rows,
        &labels,
        &train_idx,
        &holdout_idx,
        &cfg,
        BagConvention::SkipGram,
    ) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("battery035[{suite}]: candidate training failed: {e} — REFUSED");
            std::process::exit(2);
        }
    };
    let candidate_ok = score_rows_conv(&candidate.model, &test_rows, BagConvention::SkipGram);

    let Some(diff) = paired_lb95(&candidate_ok, &incumbent_ok) else {
        eprintln!("battery035[{suite}]: paired stat refused — REFUSED");
        std::process::exit(2);
    };
    let se = diff.se;
    let delta = (0.01f64).max(2.5 * se);
    let lb_bonf = diff.mean - Z_BONF * se;
    let candidate_acc =
        candidate_ok.iter().filter(|ok| **ok).count() as f64 / candidate_ok.len() as f64;
    let incumbent_acc =
        incumbent_ok.iter().filter(|ok| **ok).count() as f64 / incumbent_ok.len() as f64;

    eprintln!(
        "battery035[{suite}]: incumbent {incumbent_acc:.4} vs candidate {candidate_acc:.4} | n = {}",
        candidate_ok.len()
    );
    eprintln!(
        "battery035[{suite}]: mean Δ {:+.4} · lb95 {:+.4} · lb_bonf(α=0.05/(2·{K_ELECTION})) {lb_bonf:+.4} · δ {delta:.4}",
        diff.mean, diff.lb95
    );

    // The 035 trial: `lb_bonf > 0` is THE gate — δ's regression band
    // cannot fire before the bound already failed (δ ≥ 1pp ⇒ the band
    // implies lb_bonf far below 0), so the branch below is explicit
    // dead-code documentation, kept for the law's statement. The
    // candidate fails its OWN suite if it sits below the incumbent − δ;
    // it seats only if lb_bonf > 0 AND it is not below that band. Other
    // suites are never read.
    if candidate_acc < incumbent_acc - delta {
        println!(
            "VERDICT 035: FAIL (regression band) — candidate below incumbent − δ on its own suite; the incumbent keeps the seat and the candidacy is DEAD (F3 one-shot)."
        );
        std::process::exit(1);
    }
    if lb_bonf > 0.0 {
        println!(
            "VERDICT 035: PASS — lb_bonf {lb_bonf:+.4} > 0 (multiplicity paid, k = {K_ELECTION}); the per-suite law seats banking77. F2 (serve gates: ≤ +3 µs p50, +10% p99, < +5% artifact bytes, arena regression ≤ δ with LB95 > −δ) still applies before the seat moves."
        );
    } else {
        println!(
            "VERDICT 035: FAIL (multiplicity bar) — lb_bonf {lb_bonf:+.4} ≤ 0; the incumbent keeps the seat and the candidacy is DEAD (F3 one-shot)."
        );
        std::process::exit(1);
    }
}

/// Per-row correctness for the folded NBSVM Specialist, bagged under the
/// convention the run trained under (the 034 battery's own law).
fn nbsvm_score(run: &NbsvmRun, rows: &[SuiteRow]) -> Vec<bool> {
    let conv = if run.presence_norm {
        BagConvention::Presence
    } else {
        BagConvention::Count
    };
    score_rows_conv(&run.model, rows, conv)
}

/// Per-row correctness for a Specialist, bagged under `conv`.
fn score_rows_conv<S>(model: &S, rows: &[SuiteRow], conv: BagConvention) -> Vec<bool>
where
    S: BagScorer,
{
    let mut bag = Vec::new();
    let mut scratch = Vec::new();
    let mut scores = vec![0.0f32; model.labels().len()];
    rows.iter()
        .map(|r| {
            conv.bag_into(r.text.as_bytes(), &mut bag, &mut scratch);
            model.scores_into_bag(&bag, &mut scores);
            let best = {
                let mut best = 0usize;
                for (i, &s) in scores.iter().enumerate().skip(1) {
                    if s > scores[best] {
                        best = i;
                    }
                }
                best
            };
            model.labels()[best] == r.label
        })
        .collect()
}

/// The shared scorer surface (the two Specialist types, same field law).
trait BagScorer {
    fn labels(&self) -> &[String];
    fn scores_into_bag(&self, bag: &[(u32, f32)], out: &mut [f32]);
}

impl BagScorer for riir_instinct::Specialist {
    fn labels(&self) -> &[String] {
        &self.labels
    }
    fn scores_into_bag(&self, bag: &[(u32, f32)], out: &mut [f32]) {
        self.scores_into(bag, out);
    }
}

impl BagScorer for riir_instinct::instinct_specialist::Specialist {
    fn labels(&self) -> &[String] {
        &self.labels
    }
    fn scores_into_bag(&self, bag: &[(u32, f32)], out: &mut [f32]) {
        self.scores_into(bag, out);
    }
}

// The nbsvm lane's re-exports (the example's view of the trainer).

/// The paired-stat law this trial's bar builds on, pinned (the
/// `stats::PairedDiff` reimplemented in `paired_lb95`): se = √(2/3)/2 on
/// the canonical 4-row input, and the two-sided bounds mean ∓ Z95·se.
/// Run with `cargo test --example plan035_battery` (the trial's
/// `cargo run` does NOT execute tests — the gate runs them first).
#[cfg(test)]
mod tests {
    use riir_instinct::instinct_nbsvm::{Z95, paired_lb95};

    #[test]
    fn paired_lb95_known_values() {
        let a = [true, true, false, false];
        let b = [true, false, true, false];
        let d = paired_lb95(&a, &b).expect("paired");
        assert_eq!(d.mean, 0.0);
        let se = (2.0f64 / 3.0).sqrt() / 2.0;
        assert!((d.se - se).abs() < 1e-12);
        assert!((d.lb95 - (-Z95 * se)).abs() < 1e-12);
        assert!(paired_lb95(&a[..1], &b).is_none());
        assert!(paired_lb95(&[], &[]).is_none());
    }

    /// The Bonferroni constant is the two-sided normal quantile at
    /// α = 0.05/(2k) — the same family Z95 belongs to (Z95 =
    /// Φ⁻¹(1 − 0.05/2) = 1.95996…; this trial's z = Φ⁻¹(1 − 0.05/14)).
    /// Guards against silently swapping in a different convention: the
    /// pinned consts must equal the reference quantiles to 1e−9.
    #[test]
    fn z_bonf_is_bonferroni_over_two_sided_z95() {
        // Reference values (high-precision normal quantiles, independent
        // computation of Φ⁻¹ at the two family points):
        const Z95_REF: f64 = 1.959_963_984_540_054; // Φ⁻¹(1 − 0.025)
        const Z_BONF_REF: f64 = 2.694_795_757_509_066; // Φ⁻¹(1 − 0.05/14)
        assert!(
            (Z95 - Z95_REF).abs() < 1e-9,
            "Z95 convention drifted: {Z95}"
        );
        assert!(
            (super::Z_BONF - Z_BONF_REF).abs() < 1e-9,
            "Z_BONF is not Φ⁻¹(1 − 0.05/14): {}",
            super::Z_BONF
        );
        // And the family relation itself: z is strictly deeper than Z95,
        // at exactly the k-elected depth (monotone guard).
        assert!(super::Z_BONF > Z95, "Bonferroni z must exceed Z95");
    }
}

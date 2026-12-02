//! Issue 034 T3/T4/T5 — the twinarm battery: per seated suite, the
//! incumbent-convention trainer vs the SkipGram candidate, scored on ONE
//! frozen, label-stratified test read under the standing twinarm winner
//! law (paired LB95 > 0; δ = max(1.0pp, 2.5·SE) the regression band).
//!
//! Suites (the seated set — the issue's own mapping):
//! - `banking77`: incumbent = the **Presence** NBSVM v2 lane (re-trained
//!   deterministically — the seated artifact's own trainer); candidate =
//!   Arm-A SkipGram.
//! - every other suite (typed_decisions + defaults): incumbent =
//!   Arm-A **Count**; candidate = Arm-A SkipGram.
//!
//! FROZEN-READ DISCIPLINE: the test split is read ONCE per suite, after
//! both arms are trained; the channel list (unigrams + skip-bigram +
//! gaps 2..=3) was pinned in the issue BEFORE any read. A regression
//! beyond δ demotes the widened law and keeps the incumbent (T5). A
//! partial run REPORTS but seats nothing.
//!
//! Run:
//! ```text
//! cargo run --release --features plan503_gdn_lm --example plan034_battery -- \
//!     --datasets ../riir-reflex/.raw/datasets \
//!     --suites ag_news,emotion,sst5,massive_intent_en,xnli_en,prompt_injections,banking77
//! ```
//! (`plan503_gdn_lm` gates the example target only because the trainer
//! twins live behind the lane's feature set; the battery itself is pure
//! CPU + the arena datasets.)

use riir_instinct::instinct_nbsvm::{
    NbsvmConfig, NbsvmRun, PairedDiff, load_suite_split, paired_lb95, train_nbsvm,
};
use riir_instinct::instinct_specialist::{ArmAConfig, SuiteRow, stratified_holdout, train_arm_a};
use riir_instinct::specialist::BagConvention;

use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let datasets = args
        .iter()
        .position(|a| a == "--datasets")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("../riir-reflex/.raw/datasets"));
    let suites: Vec<String> = args
        .iter()
        .position(|a| a == "--suites")
        .and_then(|i| args.get(i + 1))
        .map(|s| s.split(',').map(|x| x.to_string()).collect())
        .unwrap_or_else(|| {
            [
                "ag_news",
                "emotion",
                "sst5",
                "massive_intent_en",
                "xnli_en",
                "prompt_injections",
                "banking77",
            ]
            .iter()
            .map(|s| (*s).to_string())
            .collect()
        });

    let mut demoted = Vec::new();
    let mut promoted = Vec::new();
    let mut invalid = Vec::new();

    for suite in &suites {
        let banking = suite == "banking77";
        eprintln!(
            "battery[{suite}]: incumbent = {}",
            if banking {
                "presence-nbsvm (re-trained)"
            } else {
                "count-logistic (Arm-A)"
            }
        );

        // Train + test rows (the test split read ONCE — the frozen read).
        let train_rows = match load_suite_split(&datasets, suite, "train") {
            Ok(r) => r,
            Err(e) => {
                eprintln!(
                    "battery[{suite}]: train load failed: {e} — suite SKIPPED (partial run reports, seats nothing)"
                );
                invalid.push(suite.clone());
                continue;
            }
        };
        let test_rows = match load_suite_split(&datasets, suite, "test") {
            Ok(r) => r,
            Err(e) => {
                eprintln!("battery[{suite}]: test load failed: {e} — suite SKIPPED");
                invalid.push(suite.clone());
                continue;
            }
        };

        // The label universe (the trainer's own law).
        let mut labels: Vec<String> = Vec::new();
        for r in &train_rows {
            if !labels.contains(&r.label) {
                labels.push(r.label.clone());
            }
        }

        // The label-stratified split (the incumbent law): the holdout is
        // the model-selection slice; the FROZEN read is the test split.
        let (holdout_idx, train_idx) =
            stratified_holdout(&train_rows, (train_rows.len() / 10).max(labels.len() * 4));

        // Per-row correctness on the frozen test read (paired: same rows
        // both arms).
        let (incumbent_ok, candidate_ok) = if banking {
            banking77_pair(
                &datasets,
                suite,
                &train_rows,
                &train_idx,
                &holdout_idx,
                &labels,
                &test_rows,
            )
        } else {
            count_suite_pair(&train_rows, &train_idx, &holdout_idx, &labels, &test_rows)
        };
        let Some((incumbent_ok, candidate_ok)) = incumbent_ok.zip(candidate_ok) else {
            eprintln!("battery[{suite}]: training failed — suite SKIPPED");
            invalid.push(suite.clone());
            continue;
        };

        // The winner law: paired LB95 > 0 on the frozen read; a candidate
        // regression beyond δ = max(1.0pp, 2.5·SE) demotes.
        let Some(diff) = inst_nbsvm_paired_lb95(&candidate_ok, &incumbent_ok) else {
            eprintln!("battery[{suite}]: paired stat refused — suite SKIPPED");
            invalid.push(suite.clone());
            continue;
        };
        let se = diff.se;
        let delta = (0.01f64).max(2.5 * se);
        let candidate_acc =
            candidate_ok.iter().filter(|ok| **ok).count() as f64 / candidate_ok.len() as f64;
        let incumbent_acc =
            incumbent_ok.iter().filter(|ok| **ok).count() as f64 / incumbent_ok.len() as f64;
        eprintln!(
            "battery[{suite}]: incumbent {incumbent_acc:.4} vs candidate {candidate_acc:.4} \
             | mean Δ {:+.4} lb95 {:+.4} δ {delta:.4}",
            diff.mean, diff.lb95
        );
        if candidate_acc < incumbent_acc - delta {
            demoted.push(suite.clone());
        } else if diff.lb95 > 0.0 {
            promoted.push(suite.clone());
        }
        // else: within the noise band — the incumbent keeps the seat, no
        // demotion, no promotion (the law's honest middle).
    }

    println!("\n=== BATTERY VERDICT ===");
    println!("promoted (lb95 > 0): {promoted:?}");
    println!("demoted (regression beyond δ): {demoted:?}");
    println!("skipped/invalid: {invalid:?}");
    if !demoted.is_empty() {
        println!(
            "VERDICT: the widened law DEMOTED on the demoted suites — the incumbents keep their seats (T5's falsifier)."
        );
    } else if promoted.len() == suites.len() {
        println!(
            "VERDICT: the widened law carried every seated suite — the referee (the standing twinarm law) adjudicates the seat."
        );
    } else {
        println!(
            "VERDICT: mixed/partial — the incumbents keep their seats on the non-promoted suites; a partial run REPORTS but seats nothing (T5)."
        );
    }
}

/// The Count-incumbent suites: incumbent = Arm-A Count, candidate = Arm-A
/// SkipGram. Same trainer, same split, same schedule — ONLY the bag
/// channel changes (the issue's controlled comparison).
fn count_suite_pair(
    train_rows: &[SuiteRow],
    train_idx: &[usize],
    holdout_idx: &[usize],
    labels: &[String],
    test_rows: &[SuiteRow],
) -> (Option<Vec<bool>>, Option<Vec<bool>>) {
    let cfg = ArmAConfig::default();
    let incumbent = match train_arm_a(train_rows, labels, train_idx, holdout_idx, &cfg) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("count_suite_pair: incumbent training failed: {e}");
            return (None, None);
        }
    };
    let candidate = match trainer_skip(train_rows, labels, train_idx, holdout_idx, &cfg) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("count_suite_pair: candidate training failed: {e}");
            return (None, None);
        }
    };
    (
        Some(score_rows_conv(
            &incumbent.model,
            test_rows,
            BagConvention::Count,
        )),
        Some(score_rows_conv(
            &candidate.model,
            test_rows,
            BagConvention::SkipGram,
        )),
    )
}

/// The Arm-A trainer under the SkipGram convention (the conv override).
fn trainer_skip(
    rows: &[SuiteRow],
    labels: &[String],
    train_idx: &[usize],
    holdout_idx: &[usize],
    cfg: &ArmAConfig,
) -> Result<riir_instinct::instinct_specialist::ArmARun, String> {
    // The conv override rides train_core (crate-visible); the example
    // reaches it through the pub train_arm_a path — so this shim lives
    // behind a re-exported trainer entry: train through the conv by
    // training and RE-BAGGING is NOT honest — instead the trainer entry
    // point is exposed via the crate's conv thread. Call it directly:
    riir_instinct::instinct_specialist::train_arm_a_conv(
        rows,
        labels,
        train_idx,
        holdout_idx,
        cfg,
        BagConvention::SkipGram,
    )
}

/// banking77's pair: incumbent = the Presence NBSVM v2 lane re-trained
/// (its own deterministic trainer); candidate = Arm-A SkipGram.
fn banking77_pair(
    datasets: &PathBuf,
    suite: &str,
    train_rows: &[SuiteRow],
    train_idx: &[usize],
    holdout_idx: &[usize],
    labels: &[String],
    test_rows: &[SuiteRow],
) -> (Option<Vec<bool>>, Option<Vec<bool>>) {
    let _ = (datasets, suite);
    // Incumbent: the NBSVM v2 trainer (the seated artifact's own law).
    let ncfg = NbsvmConfig::default();
    let incumbent = match inst_nbsvm_train(train_rows, labels, train_idx, holdout_idx, &ncfg) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("banking77_pair: nbsvm training failed: {e}");
            return (None, None);
        }
    };
    let incumbent_ok = inst_nbsvm_score(&incumbent, test_rows);
    // Candidate: Arm-A SkipGram (the conv override).
    let cfg = ArmAConfig::default();
    let candidate = match trainer_skip(train_rows, labels, train_idx, holdout_idx, &cfg) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("banking77_pair: candidate training failed: {e}");
            return (None, None);
        }
    };
    let candidate_ok = score_rows_conv(&candidate.model, test_rows, BagConvention::SkipGram);
    (Some(incumbent_ok), Some(candidate_ok))
}

/// Per-row correctness for EITHER Specialist type (the trainer and
/// consumer types share the field names — labels/w/b — and the same
/// scores_into shape), bagged under `conv`.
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

fn inst_nbsvm_train(
    rows: &[SuiteRow],
    labels: &[String],
    train_idx: &[usize],
    holdout_idx: &[usize],
    cfg: &NbsvmConfig,
) -> Result<NbsvmRun, String> {
    train_nbsvm(rows, labels, train_idx, holdout_idx, cfg)
}

fn inst_nbsvm_score(run: &NbsvmRun, rows: &[SuiteRow]) -> Vec<bool> {
    // NbsvmRun's folded model IS a Specialist (the T3 hand-off law) — the
    // same logistic scorer, fed the PRESENCE convention the run trained
    // under (`presence_norm` rides the run).
    let conv = if run.presence_norm {
        BagConvention::Presence
    } else {
        BagConvention::Count
    };
    score_rows_conv(&run.model, rows, conv)
}

fn inst_nbsvm_paired_lb95(a: &[bool], b: &[bool]) -> Option<PairedDiff> {
    paired_lb95(a, b)
}

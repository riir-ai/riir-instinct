//! Issue 035 F2(a) — the candidate's DECISION-PATH latency face, measured
//! on the banking77 frozen test read (n = 3076) with the per-case buffers
//! reused (the serve-path law: allocation at boot, never per decision).
//!
//! Basis (pre-registered in .issues/035_per_suite_candidate_law.md):
//! Bench 012's banking77 single test read, specialist-decision rows —
//! A1 = p50 6 µs / p99 20 µs. Bars: candidate p50 ≤ 9 µs (6 + 3 headroom,
//! the SkipGram bag is strictly larger than Presence — the gate protects
//! the bag-build cost class), p99 ≤ 22 µs (20 × 1.10).
//!
//! Method: warmup pass first (page cache + allocator settle), then ONE
//! timed pass, per-case `Instant`, single thread, release build — the
//! same per-case work shape the served A1 path does (bag_into +
//! scores_into_bag + argmax).
//!
//! Run: cargo run --release --example plan035_f2_latency -- \
//!          --datasets ../riir-reflex/.raw/datasets
use riir_instinct::instinct_nbsvm::{NbsvmConfig, load_suite_split, train_nbsvm};
use riir_instinct::instinct_specialist::{ArmAConfig, stratified_holdout, train_arm_a_conv};
use riir_instinct::specialist::BagConvention;

use std::path::PathBuf;
use std::time::Instant;

fn percentile(v: &mut [f64], p: f64) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let idx = ((v.len() as f64 - 1.0) * p).round() as usize;
    v[idx.min(v.len() - 1)]
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let datasets = args
        .iter()
        .position(|a| a == "--datasets")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("../riir-reflex/.raw/datasets"));
    let suite = "banking77";

    let train_rows = load_suite_split(&datasets, suite, "train").expect("train split");
    let test_rows = load_suite_split(&datasets, suite, "test").expect("test split");

    let mut labels: Vec<String> = Vec::new();
    for r in &train_rows {
        if !labels.contains(&r.label) {
            labels.push(r.label.clone());
        }
    }
    let (holdout_idx, train_idx) =
        stratified_holdout(&train_rows, (train_rows.len() / 10).max(labels.len() * 4));

    // Candidate: Arm-A SkipGram (the trial's trainer). Incumbent: the
    // Presence NBSVM v2 lane (the seated class) — measured too, so the
    // face carries its own basis row.
    let cfg = ArmAConfig::default();
    let candidate = train_arm_a_conv(
        &train_rows,
        &labels,
        &train_idx,
        &holdout_idx,
        &cfg,
        BagConvention::SkipGram,
    )
    .expect("candidate training");
    let ncfg = NbsvmConfig::default();
    let incumbent_run = train_nbsvm(&train_rows, &labels, &train_idx, &holdout_idx, &ncfg)
        .expect("incumbent training");

    eprintln!(
        "f2a[{suite}]: n = {} test rows — warmup pass, then one timed pass (buffers reused, single thread)",
        test_rows.len()
    );

    // The per-case decision closure shape (the served path): bag build +
    // scores + argmax. Buffers allocated ONCE here (boot), reused per
    // case — never inside the timed region.
    let mut bag: Vec<(u32, f32)> = Vec::new();
    let mut scratch: Vec<u32> = Vec::new();

    fn measure<S: BagScorer>(
        model: &S,
        conv: BagConvention,
        rows: &[riir_instinct::instinct_specialist::SuiteRow],
        bag: &mut Vec<(u32, f32)>,
        scratch: &mut Vec<u32>,
    ) -> Vec<f64> {
        let mut scores = vec![0.0f32; model.labels().len()];
        // Warmup pass (untimed).
        for r in rows {
            conv.bag_into(r.text.as_bytes(), bag, scratch);
            model.scores_into_bag(bag, &mut scores);
        }
        // Timed pass.
        let mut per_case_us = Vec::with_capacity(rows.len());
        for r in rows {
            let t0 = Instant::now();
            conv.bag_into(r.text.as_bytes(), bag, scratch);
            model.scores_into_bag(bag, &mut scores);
            let mut best = 0usize;
            for (i, &s) in scores.iter().enumerate().skip(1) {
                if s > scores[best] {
                    best = i;
                }
            }
            let _ = best;
            per_case_us.push(t0.elapsed().as_secs_f64() * 1e6);
        }
        per_case_us
    }

    let candidate_us = measure(
        &candidate.model,
        BagConvention::SkipGram,
        &test_rows,
        &mut bag,
        &mut scratch,
    );
    let incumbent_conv = if incumbent_run.presence_norm {
        BagConvention::Presence
    } else {
        BagConvention::Count
    };
    let incumbent_us = measure(
        &incumbent_run.model,
        incumbent_conv,
        &test_rows,
        &mut bag,
        &mut scratch,
    );

    let cand_p50 = percentile(&mut candidate_us.clone(), 0.50);
    let cand_p99 = percentile(&mut candidate_us.clone(), 0.99);
    let inc_p50 = percentile(&mut incumbent_us.clone(), 0.50);
    let inc_p99 = percentile(&mut incumbent_us.clone(), 0.99);

    eprintln!(
        "f2a[{suite}]: candidate (skip_gram) p50 {cand_p50:.2} µs · p99 {cand_p99:.2} µs | incumbent ({}) p50 {inc_p50:.2} µs · p99 {inc_p99:.2} µs",
        incumbent_conv.name()
    );
    eprintln!(
        "f2a[{suite}]: bars — p50 ≤ 9.00 µs (6 + 3 headroom), p99 ≤ 22.00 µs (20 × 1.10); Bench 012 A1 basis: p50 6 µs, p99 20 µs"
    );

    if cand_p50 <= 9.0 && cand_p99 <= 22.0 {
        println!("VERDICT F2(a): PASS — candidate decision path within the pre-registered latency bars.");
    } else {
        println!(
            "VERDICT F2(a): FAIL — candidate p50 {cand_p50:.2} µs (bar 9.00) / p99 {cand_p99:.2} µs (bar 22.00); the candidacy is DEAD (F3 one-shot)."
        );
        std::process::exit(1);
    }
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

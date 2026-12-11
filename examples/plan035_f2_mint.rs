//! Issue 035 F2(d) prep — mint the candidate's seat artifact + measure
//! the CANDIDATE-POSTURE arena read on banking77 (the F2(d) face), paired
//! against Bench 012's frozen incumbent-posture row (A1 0.828, 500
//! questions, `correct` per question — the published read).
//!
//! THE SWAP LAW (specialist.rs `check_winner_file`): a convention swap
//! must "update winner_bridge in the same change as the swap". The F2(d)
//! measurement REQUIRES the candidate posture (winner_bridge →
//! banking77_skipgram_v1.bin + SkipGram bags) — the same edit that
//! becomes the SEAT if the read passes, and is REVERTED if it fails
//! (the falsifier decides whether the swap lands). This example mints
//! the artifact (encode + blake3 + decode self-check) and prints the
//! paired-reading bar; the arena run itself is driven by the caller.
//!
//! Run:
//!   cargo run --release --example plan035_f2_mint -- \
//!       --datasets ../riir-reflex/.raw/datasets \
//!       --out artifacts/cache
use riir_instinct::instinct_nbsvm::load_suite_split;
use riir_instinct::instinct_specialist::{
    ArmAConfig, SuiteRow, encode_artifact, stratified_holdout, train_arm_a_conv,
};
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
    let out_dir = args
        .iter()
        .position(|a| a == "--out")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("artifacts/cache"));
    let suite = "banking77";

    // The trial's trainer + split (bit-identical to the F1 battery: same
    // rows, same label universe, same stratified holdout law).
    let train_rows: Vec<SuiteRow> = load_suite_split(&datasets, suite, "train").expect("train");
    let _test_rows: Vec<SuiteRow> = load_suite_split(&datasets, suite, "test").expect("test");
    let mut labels: Vec<String> = Vec::new();
    for r in &train_rows {
        if !labels.contains(&r.label) {
            labels.push(r.label.clone());
        }
    }
    let (holdout_idx, train_idx) =
        stratified_holdout(&train_rows, (train_rows.len() / 10).max(labels.len() * 4));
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

    // Mint + verify (the producer's artifact must decode; weights are
    // bytes on disk, never committed).
    let bytes = encode_artifact(suite, &candidate.model);
    let seal = blake3::hash(&bytes);
    if let Err(e) = riir_instinct::specialist::decode_artifact(&bytes) {
        eprintln!("f2mint: ARTIFACT SELF-CHECK FAILED — {e}");
        std::process::exit(2);
    }
    std::fs::create_dir_all(&out_dir).expect("create out dir");
    let path = out_dir.join("banking77_skipgram_v1.bin");
    std::fs::write(&path, &bytes).expect("write artifact");
    println!(
        "f2mint: {suite} artifact {} ({} bytes, blake3 {}) — decoded OK",
        path.display(),
        bytes.len(),
        &seal.to_hex()[..16]
    );
    println!(
        "f2mint: next — winner_bridge banking77 → (Some(\"banking77_skipgram_v1.bin\"), SkipGram) in the same change, then:
  cargo run --release --bin arena -- --suite banking77 --winners-dir {} --out <tmp-out>
paired face vs Bench 012's frozen banking77 A1 row (correct[500], acc 0.828): paired LB95 ≤ −δ demotes (the pre-registered F2(d) bar).",
        out_dir.display()
    );
}

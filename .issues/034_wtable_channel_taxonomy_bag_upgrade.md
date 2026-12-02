# Issue 034: wtable-lm channel taxonomy — widen the twinarm bag law (skip-gram + concept-geometry BagConvention variants), winner-law gated PoC
**Status:** open — fusion idea from katgpt-rs Research 702 (wtable-lm distill); PoC-sized; the standing referee adjudicates.
**Claimed:** zed-855fbbbd@amo, 1796209356, expires 2026-12-02T19:00:00+00:00

**Source:** Kim, "A Language Model Architecture Whose Initial Weights an LLM Can Write as Code" (preprints.org 202611.3172, 2026-11-30, MIT code @ `970a1fcc`). Distilled record: `../katgpt-rs/.research/702_wtable_lm_Corpus_Compiler_WSP.md`.

## The gap (signal-diffed, not assumed; reviewer-verified)

The twinarm feature law is dispatched through `BagConvention::{Count, Presence}` (`riir-instinct/src/specialist.rs:137`, single dispatch — "every bag-building call site goes through here so a convention can never desync from the artifact it feeds"): **Count** = L2-normalized COUNT bags, the Issue-576 v1 winners; **Presence** = L2-normalized PRESENCE bags, the Issue-579 nbsvm v2 winner (seated: `banking77_nbsvm_v2.bin`). Both spellings count **unigram + bigram** events only (FNV-1a 64 → `mod 2^17`; reviewer verified both builder copies: `specialist.rs:84` + `instinct_specialist.rs:171`). wtable-lm's serving bank demonstrates two channel families our bag law does not carry:

1. **Skip-gram channels** — (earlier token, bounded gap g, later token) events; counting-only, key-derivation change, zero training. Bounded gaps keep the key space enumerable.
2. **Concept/synonym-cluster channels** — count `hash(cluster_id)` instead of `hash(token)`, where the cluster assignment is closed-form offline geometry: nearest neighbor in a truncated SVD (paper: SVD-128 of the PPMI co-occurrence matrix) computed once per suite. This is what buys paraphrase-ish robustness at the feature level.

NOT transferring (recorded so nobody re-litigates): wtable's in-context channels (induction/cache/repetition) need token positions — bag scorers have none; the two hot-swappable rule channels are already covered by our lane/artifact hot-swap system — nothing to import.

## The PoC (pre-registered; the standing referee; nothing may be added after the first frozen read)

- [x] T1 — LANDED 2026-12-02 (`f1afbbc`, zed-855fbbbd@amo): `src/wtable_channels.rs` (the skip walk — unigrams + gap-1 bigrams with the DOMAIN-SEPARATED skip-bigram salt + gaps 2..=3 skip pairs, per-gap salts; the CTBL1 concept table — BLAKE3-sealed, absent-token-keeps-own-hash fallback, the seat's install/uninstall window; the concept-mapped walk) + `BagConvention::{SkipGram, SkipGramConcept}` behind the EXISTING dispatch + the trainer twins in lockstep (`instinct_specialist::skip_gram_bag_into` + `instinct_nbsvm::skip_gram_presence_bag_into`) + the mirror tests extended + T4's demotion gate (no table ⇒ SkipGramConcept == SkipGram byte-identical). Gates 123/123, clippy -D, rustfmt. NO seated winner carries the new conventions (candidates — T3's battery adjudicates).
- [ ] T2 — Compile per-suite SVD geometry tables once (cluster-id assignments), BLAKE3-sealed beside the RISP artifact; if the compile exceeds ~1 min CPU per suite or the table is too large to seal comfortably, the concept channel drops and the PoC proceeds skip-gram-only (a partial PASS seats nothing — it reports).
- [ ] T3 — Per-suite battery under the twin arms (gold + distilled), each suite scored against ITS OWN seated winner convention as the incumbent baseline (banking77 vs the **Presence** incumbent `banking77_nbsvm_v2`; typed_decisions + defaults vs **Count**): paired LB95 > 0 on ONE frozen, label-stratified test read — the standing twinarm winner law, unchanged. Channel list pinned BEFORE any frozen read.
- [ ] T4 — Gates: channels demoted ⇒ bit-identical bags (feature-off byte-identity); alloc-free bag build; per-channel ablation arms reported.
- [ ] T5 — Falsifiers (pre-stated): any seated-suite regression beyond the paired noise band (δ = max(1.0pp, 2.5·SE)) demotes the widened law and keeps the incumbent; a partial-scope run (T2's drop) may REPORT but seats nothing.

**Cost:** heads retrain in seconds per domain (the trainer's own property); SVD geometry compile seconds-to-~1 min CPU per suite; whole battery < 1 CPU-hour across the seated suites.

## Route

Unowned. Any lane holding the trainer env (arena datasets + teacher dumps + frozen-read discipline — the instinct specialist trainer lane) claims with a lease. Provenance chain: Research 702 → this issue → (on landing) the winner-law bench record + a Research 702 status update.

Session: zed-research-wtable@m3, epoch 1796206839

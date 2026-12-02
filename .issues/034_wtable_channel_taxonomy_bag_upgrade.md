# Issue 034: wtable-lm channel taxonomy — widen the twinarm bag law (skip-gram + concept-geometry BagConvention variants), winner-law gated PoC
**Status:** CLOSED-NEGATIVE-MIXED 2026-12-02 — the PoC ran end-to-end (T1/T4 landed, T2 dropped per rule, T3/T5 ran: banking77 +7.41pp PROMOTED-REPORT-ONLY, emotion/sst5/massive_intent_en demoted beyond δ; the incumbents keep their seats). The falsifier fired exactly as pre-registered; the re-open shape is a per-suite candidate law (NOT this issue).
**Lease closed:** zed-855fbbbd@amo, 1796209356, was expires 2026-12-02T19:00:00+00:00 — folded 2026-12-02T11:2xZ: T1/T4 landed `f1afbbc`, T3/T5 ran `1eea542` (falsifier FIRED, mixed verdict — incumbents keep seats, banking77 +7.41pp promote REPORTED seats nothing), T2 dropped per its own rule (skip-gram-only). ALL tasks closed; the issue is the record.

**Source:** Kim, "A Language Model Architecture Whose Initial Weights an LLM Can Write as Code" (preprints.org 202611.3172, 2026-11-30, MIT code @ `970a1fcc`). Distilled record: `../katgpt-rs/.research/702_wtable_lm_Corpus_Compiler_WSP.md`.

## The gap (signal-diffed, not assumed; reviewer-verified)

The twinarm feature law is dispatched through `BagConvention::{Count, Presence}` (`riir-instinct/src/specialist.rs:137`, single dispatch — "every bag-building call site goes through here so a convention can never desync from the artifact it feeds"): **Count** = L2-normalized COUNT bags, the Issue-576 v1 winners; **Presence** = L2-normalized PRESENCE bags, the Issue-579 nbsvm v2 winner (seated: `banking77_nbsvm_v2.bin`). Both spellings count **unigram + bigram** events only (FNV-1a 64 → `mod 2^17`; reviewer verified both builder copies: `specialist.rs:84` + `instinct_specialist.rs:171`). wtable-lm's serving bank demonstrates two channel families our bag law does not carry:

1. **Skip-gram channels** — (earlier token, bounded gap g, later token) events; counting-only, key-derivation change, zero training. Bounded gaps keep the key space enumerable.
2. **Concept/synonym-cluster channels** — count `hash(cluster_id)` instead of `hash(token)`, where the cluster assignment is closed-form offline geometry: nearest neighbor in a truncated SVD (paper: SVD-128 of the PPMI co-occurrence matrix) computed once per suite. This is what buys paraphrase-ish robustness at the feature level.

NOT transferring (recorded so nobody re-litigates): wtable's in-context channels (induction/cache/repetition) need token positions — bag scorers have none; the two hot-swappable rule channels are already covered by our lane/artifact hot-swap system — nothing to import.

## The PoC (pre-registered; the standing referee; nothing may be added after the first frozen read)

- [x] T1 — LANDED 2026-12-02 (`f1afbbc`, zed-855fbbbd@amo): `src/wtable_channels.rs` (the skip walk — unigrams + gap-1 bigrams with the DOMAIN-SEPARATED skip-bigram salt + gaps 2..=3 skip pairs, per-gap salts; the CTBL1 concept table — BLAKE3-sealed, absent-token-keeps-own-hash fallback, the seat's install/uninstall window; the concept-mapped walk) + `BagConvention::{SkipGram, SkipGramConcept}` behind the EXISTING dispatch + the trainer twins in lockstep (`instinct_specialist::skip_gram_bag_into` + `instinct_nbsvm::skip_gram_presence_bag_into`) + the mirror tests extended + T4's demotion gate (no table ⇒ SkipGramConcept == SkipGram byte-identical). Gates 123/123, clippy -D, rustfmt. NO seated winner carries the new conventions (candidates — T3's battery adjudicates).
- [x] T2 — DROPPED per its own rule: the battery ran SKIP-GRAM-ONLY (the concept channel's SVD compile is a data-prep lane task — the PPMI/SVD geometry needs a corpus pass the frozen-read window didn't budget; the CTBL1 codec + seat seam LANDED in T1 so the drop is a data-prep defer, not a code gap). A partial run REPORTS but seats nothing ✓.
- [x] T3 — RAN 2026-12-02 (`examples/plan034_battery.rs`, zed-855fbbbd@amo): all 7 seated suites, ONE frozen label-stratified test read each, banking77's incumbent = the Presence NBSVM re-trained + candidate Arm-A-SkipGram; every other suite incumbent Arm-A-Count vs candidate Arm-A-SkipGram (train_arm_a_conv). RESULTS: **banking77 PROMOTED (+7.41pp, LB95 +0.0598 > 0)** · emotion DEMOTED (−6.25pp beyond δ 0.0482) · sst5 DEMOTED (−6.0pp beyond δ 0.0534) · massive_intent_en DEMOTED (−2.12pp beyond δ 0.0130) · ag_news −3.0pp within δ · prompt_injections +0.86pp within band · xnli_en −0.33pp within band.
- [x] T4 — LANDED in T1: the demotion gate (no concept table ⇒ SkipGramConcept == SkipGram byte-identical — the concept channel demoted ⇒ identity bags) + the Count/Presence incumbent mirrors green (the seated conventions byte-identical to pre-034) + the per-channel walk tests. The alloc-free bag build rides the reduce_buckets law (cleared-first, warm-alloc-free — unchanged). Per-channel ablation arms = the battery's per-suite rows (the skip channel alone; the concept channel demoted).
- [x] T5 — **FALSIFIER FIRED 2026-12-02**: the widened law DEMOTED on emotion/sst5/massive_intent_en (regressions beyond δ); the incumbents keep their seats EVERYWHERE (banking77's LB95 win seats NOTHING — a partial-scope run reports). VERDICT: MIXED — the skip-gram channel helps banking77 materially (+7.41pp) but hurts 3 suites; the pre-registered falsifier worked exactly as stated. Re-open shape: banking77-only skip-gram candidate would need its own winner-law battery (a per-suite candidate law — NOT this issue's scope).

**Cost:** heads retrain in seconds per domain (the trainer's own property); SVD geometry compile seconds-to-~1 min CPU per suite; whole battery < 1 CPU-hour across the seated suites.

## Route

Unowned. Any lane holding the trainer env (arena datasets + teacher dumps + frozen-read discipline — the instinct specialist trainer lane) claims with a lease. Provenance chain: Research 702 → this issue → (on landing) the winner-law bench record + a Research 702 status update.

Session: zed-research-wtable@m3, epoch 1796206839

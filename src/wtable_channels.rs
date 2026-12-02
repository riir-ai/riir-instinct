//! Plan 503 T2.2 bring-up — issue 034 (wtable-lm channel taxonomy, katgpt-rs
//! Research 702 distill): **the skip-gram + concept-geometry bag channels**,
//! widening the twinarm bag law behind the EXISTING single dispatch.
//!
//! # The channels (the issue's T1)
//!
//! - **Skip-gram** — `(earlier token, bounded gap g, later token)` events:
//!   a key-derivation change only, zero training-law change. Bounded gaps
//!   (≤ [`SKIP_MAX_GAP`]) keep the key space enumerable. Each gap g has its
//!   own salt ([`skip_salt`]), so gap-g keys can never collide with gap-h
//!   keys or the bigram/unigram keys.
//! - **Concept** — count `hash(cluster_id)` instead of `hash(token)`:
//!   cluster assignment is closed-form offline geometry (the paper's
//!   truncated-SVD nearest neighbor), computed once per suite and carried
//!   in a [`ConceptTable`] loaded from a BLAKE3-sealed sidecar ([`T2`]).
//!
//! # The lockstep law (the issue's agreement gate)
//!
//! The widened law changes BOTH builder sides in lockstep — the trainer
//! ([`crate::instinct_specialist`], [`crate::instinct_nbsvm`]) and the
//! consumer reader ([`crate::specialist`]) — through the ONE dispatch
//! ([`crate::specialist::BagConvention::bag_into`]). The pinned cross-side
//! mirror tests are the agreement gate; a one-sided change is a contract
//! break, not a shortcut.
//!
//! # What does NOT transfer (recorded, never re-litigated)
//!
//! wtable's in-context channels (induction/cache/repetition) need token
//! positions — bag scorers have none; the two hot-swappable rule channels
//! are already covered by the lane/artifact hot-swap system.
//!
//! CPU f32 reference posture.

use crate::instinct_specialist::{WORD_SALT, fnv1a_word, token};

/// The maximum skip-gram gap the channel counts (bounded gaps keep the key
/// space enumerable — the issue's own bound).
pub const SKIP_MAX_GAP: usize = 3;

/// The per-gap salt derivation: `skip_salt(g)` must be distinct from
/// `WORD_SALT`, `BIGRAM_SALT`, and every other `skip_salt` — the domain-
/// separation test pins it.
#[must_use]
pub fn skip_salt(g: usize) -> u64 {
    // A fixed, documented derivation: the bigram salt rotated by the gap,
    // plus the gap as a domain tag (never zero for any g ≥ 2 — the
    // distinctness test).
    BIGRAM_SALT_DOMAIN.wrapping_add(0x9e37_79b9_7f4a_7c15u64.wrapping_mul(g as u64))
}

/// The skip-gram domain base (distinct from both incumbent salts).
const BIGRAM_SALT_DOMAIN: u64 = 0x0f1e_2d3c_4b5a_6978 ^ 0xa5a5_5a5a_a5a5_5a5a;

/// The skip-gram pair hash: `(earlier, gap, later)` through the same
/// FNV-1a word law the bigram uses (16-byte pair, gap-mixed salt).
#[must_use]
fn skip_pair_hash(earlier: u64, gap: usize, later: u64) -> u64 {
    let mut pair = [0u8; 16];
    pair[..8].copy_from_slice(&earlier.to_le_bytes());
    pair[8..].copy_from_slice(&later.to_le_bytes());
    fnv1a_word(&pair, skip_salt(gap))
}

/// The skip-gram event walk: the SAME tokenizer law as [`crate::
/// instinct_specialist::walk_events`] (whitespace split, edge trim, empty
/// skip, FNV-1a per word), plus, for every token pair at gap g ≤
/// [`SKIP_MAX_GAP`], a `(hash, false)` skip-gram event after the LATER
/// token (mirroring the bigram's placement after its second word — the
/// same emission-order law). Unigrams and bigrams are NOT re-emitted here
/// (the incumbent conventions carry them; the skip-gram convention's bags
/// are skip-gram + unigram + bigram, per the paper's channel family).
pub fn skip_events_into(text: &[u8], out: &mut Vec<u32>) {
    out.clear();
    // The bounded ring of the last SKIP_MAX_GAP word hashes (gap-1 is the
    // bigram, carried by the incumbent walk; the skip channel counts gaps
    // 2..=SKIP_MAX_GAP to complement it).
    let mut ring = [0u64; SKIP_MAX_GAP];
    let mut filled = 0usize;
    for raw in text.split(|b: &u8| b.is_ascii_whitespace()) {
        let t = token(raw);
        if t.is_empty() {
            continue;
        }
        let h = fnv1a_word(t, WORD_SALT);
        out.push((h % crate::instinct_specialist::VOCAB as u64) as u32);
        // Bigram (gap 1) — the incumbent walk's own event, re-emitted here
        // so the skip-gram convention's bags are self-contained.
        if filled >= 1 {
            let mut pair = [0u8; 16];
            pair[..8].copy_from_slice(&ring[0].to_le_bytes());
            pair[8..].copy_from_slice(&h.to_le_bytes());
            out.push(
                (fnv1a_word(&pair, WORD_SALT_SKIP_BIGRAM)
                    % crate::instinct_specialist::VOCAB as u64) as u32,
            );
        }
        // Skip pairs, gaps 2..=SKIP_MAX_GAP: (ring[i], h) at gap = filled
        // - i ... the ring holds the last `filled` hashes with ring[0] the
        // OLDEST; the gap between ring[i] and h is (filled - i).
        #[allow(clippy::needless_range_loop)]
        // the gap arithmetic NEEDS the index (gap = filled − i), not the
        // element
        for i in 0..filled {
            let gap = filled - i;
            if (2..=SKIP_MAX_GAP).contains(&gap) {
                out.push(
                    (skip_pair_hash(ring[i], gap, h) % crate::instinct_specialist::VOCAB as u64)
                        as u32,
                );
            }
        }
        // Shift the ring (tiny — SKIP_MAX_GAP = 3).
        if filled < SKIP_MAX_GAP {
            ring[filled] = h;
            filled += 1;
        } else {
            ring.copy_within(1.., 0);
            ring[SKIP_MAX_GAP - 1] = h;
        }
    }
}

/// The skip-gram convention's bigram salt — DISTINCT from the incumbent
/// bigram salt (domain separation: a skip-gram convention's bigram event
/// lands in a different bucket than the incumbent convention's, so a
/// mixed-convention comparison never aliases).
pub const WORD_SALT_SKIP_BIGRAM: u64 = BIGRAM_SALT_DOMAIN;

// ── concept channels (T2) ────────────────────────────────────────────────

/// The loaded concept table for the CURRENT suite seat (the dispatch's
/// lookup — the seat installs it at artifact load; tests install their
/// own and must UNINSTALL after, the single-consumer law). `None` = the
/// identity fallback.
static LOADED_TABLE: std::sync::RwLock<Option<std::sync::Arc<ConceptTable>>> =
    std::sync::RwLock::new(None);

/// Install the seat's concept table (T2's sealed sidecar, loaded beside
/// the artifact). Single-consumer: the seat owns the install/uninstall
/// window.
pub fn install_concept_table(t: std::sync::Arc<ConceptTable>) {
    *LOADED_TABLE.write().expect("concept lock") = Some(t);
}

/// Uninstall (the seat's teardown; tests call this after install).
pub fn uninstall_concept_table() {
    *LOADED_TABLE.write().expect("concept lock") = None;
}

/// The dispatch's lookup.
#[must_use]
pub fn loaded_concept_table() -> Option<std::sync::Arc<ConceptTable>> {
    LOADED_TABLE.read().expect("concept lock").clone()
}

/// The concept-mapped skip walk: the SAME skip walk, every token hash
/// mapped through the table BEFORE counting (cluster events count as
/// `hash(cluster_id)`; absent tokens keep their own hash).
pub fn skip_events_into_mapped(text: &[u8], table: &ConceptTable, out: &mut Vec<u32>) {
    out.clear();
    let mut ring = [0u64; SKIP_MAX_GAP];
    let mut filled = 0usize;
    for raw in text.split(|b: &u8| b.is_ascii_whitespace()) {
        let t = token(raw);
        if t.is_empty() {
            continue;
        }
        let h = table.cluster_of(fnv1a_word(t, WORD_SALT));
        out.push((h % crate::instinct_specialist::VOCAB as u64) as u32);
        if filled >= 1 {
            let mut pair = [0u8; 16];
            pair[..8].copy_from_slice(&ring[0].to_le_bytes());
            pair[8..].copy_from_slice(&h.to_le_bytes());
            out.push(
                (fnv1a_word(&pair, WORD_SALT_SKIP_BIGRAM)
                    % crate::instinct_specialist::VOCAB as u64) as u32,
            );
        }
        #[allow(clippy::needless_range_loop)]
        // the gap arithmetic NEEDS the index (gap = filled − i), not the
        // element
        for i in 0..filled {
            let gap = filled - i;
            if (2..=SKIP_MAX_GAP).contains(&gap) {
                out.push(
                    (skip_pair_hash(ring[i], gap, h) % crate::instinct_specialist::VOCAB as u64)
                        as u32,
                );
            }
        }
        if filled < SKIP_MAX_GAP {
            ring[filled] = h;
            filled += 1;
        } else {
            ring.copy_within(1.., 0);
            ring[SKIP_MAX_GAP - 1] = h;
        }
    }
}

/// The concept-geometry table: token-hash → cluster id, closed-form
/// offline (the paper's truncated-SVD nearest neighbor), computed once per
/// suite, BLAKE3-sealed beside the RISP artifact (T2). Loaded at artifact
/// load; the concept bag maps every token through it BEFORE hashing.
///
/// Format: `CTBL1` magic ‖ u32 n_entries ‖ entries `{u64 token_hash, u32
/// cluster}` × n ‖ BLAKE3 seal (32 B) over the payload. Absent tokens
/// keep their OWN hash (a token the SVD never saw is its own cluster —
/// the closed-form law's honest fallback).
#[derive(Debug, Clone)]
pub struct ConceptTable {
    map: std::collections::HashMap<u64, u32>,
}

pub const CONCEPT_MAGIC: &[u8; 5] = b"CTBL1";

impl ConceptTable {
    /// Load + verify the seal (BLAKE3 over the payload, the RISP law).
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < 5 + 4 + 32 {
            return Err("concept table too short".into());
        }
        if &bytes[..5] != CONCEPT_MAGIC {
            return Err(format!("bad concept magic (expected {CONCEPT_MAGIC:?})"));
        }
        let payload = &bytes[..bytes.len() - 32];
        let seal = &bytes[bytes.len() - 32..];
        let expected = blake3::hash(&payload[5..]);
        if seal != expected.as_bytes() {
            return Err("concept table seal mismatch".into());
        }
        let n = u32::from_le_bytes(payload[5..9].try_into().map_err(|_| "n")?) as usize;
        if payload.len() < 9 + n * 12 {
            return Err("truncated concept entries".into());
        }
        let mut map = std::collections::HashMap::with_capacity(n);
        for k in 0..n {
            let off = 9 + k * 12;
            let hash = u64::from_le_bytes(payload[off..off + 8].try_into().map_err(|_| "hash")?);
            let cluster = u32::from_le_bytes(
                payload[off + 8..off + 12]
                    .try_into()
                    .map_err(|_| "cluster")?,
            );
            map.insert(hash, cluster);
        }
        Ok(Self { map })
    }

    /// The cluster id for a token hash: the table's assignment, else the
    /// token's OWN hash (absent = own cluster — the honest fallback).
    #[must_use]
    pub fn cluster_of(&self, token_hash: u64) -> u64 {
        self.map
            .get(&token_hash)
            .copied()
            .map(u64::from)
            .unwrap_or(token_hash)
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.map.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Build from (token_hash, cluster) pairs (the T2 compiler's intake;
    /// the caller seals the bytes).
    #[must_use]
    pub fn from_pairs(pairs: &[(u64, u32)]) -> Self {
        let mut map = std::collections::HashMap::with_capacity(pairs.len());
        for (h, c) in pairs {
            map.insert(*h, *c);
        }
        Self { map }
    }

    /// Encode + seal (the T2 compiler's output; `decode` is the only
    /// reader).
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut pairs: Vec<(&u64, &u32)> = self.map.iter().collect();
        pairs.sort_unstable_by_key(|(h, _)| **h);
        let mut out = Vec::with_capacity(5 + 4 + pairs.len() * 12 + 32);
        out.extend_from_slice(CONCEPT_MAGIC);
        out.extend_from_slice(&(pairs.len() as u32).to_le_bytes());
        for (h, c) in pairs {
            out.extend_from_slice(&h.to_le_bytes());
            out.extend_from_slice(&c.to_le_bytes());
        }
        let seal = blake3::hash(&out[5..]);
        out.extend_from_slice(seal.as_bytes());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instinct_specialist::{BIGRAM_SALT, VOCAB};

    /// Domain separation: every skip salt differs from the incumbent
    /// salts and from each other.
    #[test]
    fn skip_salts_are_domain_separated() {
        assert_ne!(skip_salt(2), WORD_SALT);
        assert_ne!(skip_salt(2), BIGRAM_SALT);
        assert_ne!(skip_salt(2), skip_salt(3));
        assert_ne!(skip_salt(2), skip_salt(4));
        assert_ne!(skip_salt(3), skip_salt(4));
        // And the skip-bigram salt differs from the incumbent bigram salt:
        assert_ne!(WORD_SALT_SKIP_BIGRAM, BIGRAM_SALT);
    }

    /// The skip walk's shape: unigrams + gap-1 bigrams + gaps 2..=3 skip
    /// pairs, per the channel family. "a b c d" (4 tokens):
    /// unigrams 4, bigrams 3, skip-gap-2 pairs 2, skip-gap-3 pairs 1 →
    /// 10 events.
    #[test]
    fn skip_walk_event_shape() {
        let mut out = Vec::new();
        skip_events_into(b"alpha bravo charlie delta", &mut out);
        assert_eq!(out.len(), 10, "4 uni + 3 bi + 2 gap2 + 1 gap3");
    }

    /// Determinism: identical runs are byte-identical (the reduction law's
    /// precondition).
    #[test]
    fn skip_walk_deterministic() {
        let mut a = Vec::new();
        let mut b = Vec::new();
        skip_events_into(b"the quick brown fox jumps", &mut a);
        skip_events_into(b"the quick brown fox jumps", &mut b);
        assert_eq!(a, b);
    }

    /// Punctuation-only text carries no events (the tokenizer law).
    #[test]
    fn skip_walk_empty_on_punctuation() {
        let mut out = Vec::new();
        skip_events_into(b"!!! ...", &mut out);
        assert!(out.is_empty());
    }

    /// All events stay inside the VOCAB bucket space.
    #[test]
    fn skip_walk_buckets_in_vocab() {
        let mut out = Vec::new();
        skip_events_into(
            b"alpha bravo charlie delta echo foxtrot golf hotel",
            &mut out,
        );
        assert!(out.iter().all(|&b| (b as usize) < VOCAB));
    }

    /// The concept table round-trips and the absent-token fallback keeps
    /// its own hash.
    #[test]
    fn concept_table_round_trip_and_fallback() {
        let table = ConceptTable::from_pairs(&[(0xdead_beef, 7), (0x1234_5678, 3)]);
        let bytes = table.encode();
        let decoded = ConceptTable::decode(&bytes).expect("decode");
        assert_eq!(decoded.len(), 2);
        assert_eq!(decoded.cluster_of(0xdead_beef), 7);
        assert_eq!(decoded.cluster_of(0x1234_5678), 3);
        // Absent token = its own hash (the fallback).
        assert_eq!(decoded.cluster_of(0xfeed_face), 0xfeed_face);
        // Tamper = loud refusal (the seal law).
        let mut tampered = bytes.clone();
        tampered[20] ^= 0xff;
        assert!(ConceptTable::decode(&tampered).is_err());
        // Bad magic = loud refusal.
        let mut bad_magic = bytes.clone();
        bad_magic[0] = b'X';
        assert!(ConceptTable::decode(&bad_magic).is_err());
    }
}

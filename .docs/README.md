# .docs — the Instinct lane book

Numbered folders for sort order; bare-slug docs inside; a `README.md`
index per folder.

| folder | scope |
|---|---|
| [01_serving/](01_serving/) | the serving topology — selection laws, the arm vocabulary, lane lifecycle, and the extension seam |
| [03_decision_flow/](03_decision_flow/) | the composition figure — how the trained add-on composes with the free engine at answer time |
| [05_resources/](05_resources/) | the teaching docs — what Instinct is (the specialist tier) + the dev build flow; mirrored to the public resources page |

## Arena suite eligibility

For an explicit `--suite`, the arena checks the Reflex registry before loading data.
A suite with `modelless_lane: false` has no A0 baseline for fusion. The arena reports
`A0: N/A (LLM-only suite)` and exits with status 1, even with `--skip-pin-a0`.
Misspelled names still produce the unknown-suite error.

Issue 035 landed in `b48deb1bae`. Job `a0627221` passed both selection tests,
Clippy with warnings denied and CLI checks for all eight SQ suites.

# Step 3's rounds on hana, 2026-12-26 to 2026-12-27

The per-case results of step 3's three rounds on hana, main against the candidate, as [the record](../../buffer-model.md#step-3s-rounds-on-hana) summarizes them:

- `round1.md`: round 1, step 3 (base-buffer `5e4826b`, base-scheduler `8672c76`, base-http `230dbb61`), with every gate and in-process case per build kind; `round1-diagnosis.md`, counted locally, of its instruction rises, with the gate set counted with one codegen unit (section 4).
- `round2.md`: round 2, the simplification (base-buffer `9bea0cd`, base-scheduler `0d257d3`, base-http `ea47a0ae`), per case.
- `round3.md`: round 3 (base-buffer `f5e1946`, the same base-scheduler and base-http), the gate as the user revised it: instructions with `codegen-units = 1`, the client path re-timed. `round3/` holds its script, `run3.sh`, the counts, `cg1.jsonl` and `cg1-aligned.jsonl`, the client path's logs, `client/`, each cut to its result line, and `tables3.py`, which tabulates them: `python3 tables3.py .` from that directory.
- `fanout-placement/`: the diagnosis, counted and timed locally on a Zen 5 host, that fan-out's small-send slowdowns are heap placement.

Main throughout is base-http `1468c724` on base-buffer 0.4.1 and base-scheduler 0.8.1. Paths under `/tmp` in the reports are where the data was collected, not in this repository.

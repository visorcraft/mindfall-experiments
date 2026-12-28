# Cascade 3-30B-A3B — Frozen Base + Text RAG Baseline

Machine manifest: [`eval_frozen_base_text_rag.json`](eval_frozen_base_text_rag.json)

## Purpose

Establishes the End-Game Matrix **Frozen Base + Text RAG (`0` adapter)** baseline for `nvidia/Nemotron-Labs-Cascade-3-30B-A3B` across `GenCap-128` and official LongMemEval-S (`500/500`, `inv=0`, HF `Qwen/Qwen2.5-14B-Instruct` judge).

## Recorded Results (MongrelDB `ledger/cascade3/`)

- **GenCap-128:** `35/40 (87.5%)` (`coding 9/10 | factual_cs 8/10 | instr 8/10 | math 10/10`)
- **Official Wu 2025 (`500/500, inv=0`):** **`34.60%` (`173/500`)** (`+29.00pp` vs Frozen Base No-RAG `5.60%`)
  - `non_abs`: `31.49%` (`148/470`)
  - `_abs`: `83.33%` (`25/30`)
  - **False Abstention:** **`51.06%` (`240/470` — FAIL)**, `avg_w = 43.69`
  - 6-category breakdown: `KU 44.87 | MS 20.30 | SSA 71.43 | SSP 26.67 | SSU 57.14 | TR 17.29`

## Runbook

Set `$MODEL`, `$RUN`, `$MINDFALL_TRAIN`, `$RETRIEVER`, `$LME_JSON`, and `$EVAL`, then run `python -u` on `commands.{gencap,longmemeval,judge}` from [`eval_frozen_base_text_rag.json`](eval_frozen_base_text_rag.json).

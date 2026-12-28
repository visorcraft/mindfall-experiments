# Qwen4-35B-A3B — Frozen Base + Text RAG Baseline

Machine manifest: [`eval_frozen_base_text_rag.json`](eval_frozen_base_text_rag.json)

## Purpose

Establishes the End-Game Matrix **Frozen Base + Text RAG (`0` adapter)** baseline for `Qwen/Qwen4-35B-A3B` across `GenCap-192` and official LongMemEval-S (`500/500`, `inv=0`, HF `Qwen/Qwen2.5-14B-Instruct` judge).

## Recorded Results (MongrelDB `ledger/qwen4/`)

- **GenCap-192:** `34/40 (85.0%)` (`coding 10/10 | factual_cs 10/10 | math 8/10 | instr 6/10`)
- **Official Wu 2025 (`500/500, inv=0`):** **`56.80%` (`284/500`)**
  - `non_abs`: `55.32%` (`260/470`)
  - `_abs`: `80.00%` (`24/30`)
  - **False Abstention:** **`30.00%` (`141/470` — FAIL)**, `avg_w = 58.29`, `hit128 = 139`
  - 6-category breakdown: `KU 74.36 | MS 36.09 | SSA 80.36 | SSP 30.00 | SSU 84.29 | TR 48.87`

## Runbook

Set `$MODEL`, `$RUN`, `$MINDFALL_TRAIN`, `$RETRIEVER`, `$LME_JSON`, and `$EVAL`, then run `python -u` on `commands.{gencap,longmemeval,judge}` from [`eval_frozen_base_text_rag.json`](eval_frozen_base_text_rag.json).

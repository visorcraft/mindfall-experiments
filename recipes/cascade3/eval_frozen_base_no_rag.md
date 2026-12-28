# Cascade 3-30B-A3B — Frozen Base No-RAG (`mem_off`) Baseline

Machine manifest: [`eval_frozen_base_no_rag.json`](eval_frozen_base_no_rag.json)

## Purpose

Establishes the End-Game Matrix **Frozen Base No-RAG (`mem_off`, `0` adapter, `0` memory tokens)** baseline for `nvidia/Nemotron-Labs-Cascade-3-30B-A3B` on official LongMemEval-S (`500/500`, `inv=0`, HF `Qwen/Qwen2.5-14B-Instruct` judge).

## Recorded Results (MongrelDB `ledger/cascade3/`)

- **Official Wu 2025 (`500/500, inv=0`):** **`5.60%` (`28/500`)**
  - `non_abs`: **`1.28%` (`6/470`)**
  - `_abs`: `73.33%` (`22/30`)
  - `FA`: `83.62%` (`393/470`), `avg_w = 34.46`
  - 6-category breakdown: `KU 5.13 | MS 6.02 | SSA 7.14 | SSP 6.67 | SSU 7.14 | TR 3.76`

## Runbook

Set `$MODEL`, `$RUN`, `$MINDFALL_TRAIN`, `$RETRIEVER`, `$LME_JSON`, and `$EVAL`, then run `python -u` on `commands.longmemeval` followed by `commands.judge` from [`eval_frozen_base_no_rag.json`](eval_frozen_base_no_rag.json).

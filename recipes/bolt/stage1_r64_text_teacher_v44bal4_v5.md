# Bolt E4B Stage-1 Text Teacher v5 (`stage1_r64_text_teacher_v44bal4_v5`)

Machine-readable recipe: [stage1_r64_text_teacher_v44bal4_v5.json](stage1_r64_text_teacher_v44bal4_v5.json)

## Objective

Train a fresh rank-64 Bolt E4B plain-text RAG teacher on **`v44_balanced_v5`** that restores `GenCap >= 37/40` via the frozen `v2/checkpoint-90` adapter anchor (`HYP-009` compliant), lowers FA to `<= 5.0%` (`1.0%` abstention cap, zero CF template overlap), preserves personal/multi-session/temporal reasoning, and lifts canonical `Locked-120` via **1,200/1,200 verbatim complete bounded source blocks (`<= 189` exact Bolt tokens incl. EOS)**.

## Training Data (`v44_balanced_v5`)

- `p4_approach1_sft_v44_balanced_v5_docs_train.jsonl.gz` (`bb0b7b59...`, `7,929` rows, `339` abstentions): `5,774` retained core + `450` Git-parsed complete unified patches + `400` complete Rust/Python implementations + `350` `rustc`-compiled declarations (incl. `95` algebraic/math interfaces) + `450` concise code lookups + `505` verified commercial-clean W20 prose (`0` overlap across all `14` eval suites, `12.488%` 8-doc min-ID rate).
- `ood288.jsonl` (`93602fa8...`, `576` rows) + `multidoc_conflict_sft_v2.jsonl` remapped with uniform 5-digit IDs (`seed=53`, `conflict.jsonl` SHA-256 `86d8d2f1...`, `2x` upsample).
- Requires updated `train/train_approach2_mongrel_kv_lora.py` (`trainer_sha256=a4b865d4da8c6a88b18fd51b200d4f8e4b95d69126f7fce4cc8c14eb199b72cf`) preserving exact indentation, diff context, and literal protocol tags inside complete fenced source blocks (`1,200/1,200` verbatim verified).
- Cleared via `trial-db check --model bolt` (`PASS`, `config_hash=1072e5b430da610f...`).

## Training Configuration & Calibration

- Fresh BF16 base, language attention + MLP LoRA `r=64 / alpha=128 / dropout=0.05`, `lr=5e-5`, `180` steps, `save=45`, `grad_accum=16`, `--text-rag-only`, `u_shape` 8-doc padding, `symbol_loss_weight=3.5`.
- Frozen plain-anchor teacher: `stage1_r64_text_teacher_v44bal3_v2/checkpoint-90` (`3ab5623408...`), `--plain-anchor-teacher adapter --plain-anchor-weight 0.45 --plain-anchor-prob 0.50 --plain-anchor-max-new-tokens 96`.
- `--max-abstain-frac 0.01`, `--anti-refusal-weight 0.25 --anti-refusal-prob 0.75 --anti-refusal-include-access-phrases`, `--cf-mix-ratio 0`.
- Expected exposure across `2,880` microbatches: `367` complete fenced source draws, `23` abstentions (`0.80%`, cumulative `4 / 12 / 17 / 23` at steps `45 / 90 / 135 / 180`).

## Promotion Gates (All on ONE Single Checkpoint)

Evaluate `checkpoint-90 -> checkpoint-135 -> adapter_final -> checkpoint-45`:
- **GenCap 192:** `>= 37/40` (track `math_09`, `if_03`, `if_04`, `code_01`)
- **Wu 2025 (`500/500, inv=0`, local HF `Qwen/Qwen2.5-14B-Instruct`):** `>= 268/500`, `_abs >= 15/30`, `FA <= 5.0% (<= 23/470)`, `contains_gold >= 191/470`
- **Canonical Locked-120 (`prompt_text_rag`, `256` max tokens):** `>= 0.320` sym / `>= 0.320` ans / `>= 0.950` abs, `0` invalid citations, `0` unclosed fences, `0` bare citations

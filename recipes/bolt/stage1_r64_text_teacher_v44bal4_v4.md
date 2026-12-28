# Bolt Stage-1 Plain-Text Teacher v4 (`stage1_r64_text_teacher_v44bal4_v4`)

Machine-readable recipe: [stage1_r64_text_teacher_v44bal4_v4.json](stage1_r64_text_teacher_v44bal4_v4.json)

## Motivation & Forensic Diff from `v3`

Comparing `stage1_r64_text_teacher_v44bal3_v2` (`GenCap 37/40`, `Wu 260/500`, `FA 7.87%`) against `stage1_r64_text_teacher_v44bal4_v3` (`ckpt90`: `GenCap 36/40`, `Wu 263/500`, `FA 10.21%`; `adapter_final`: `GenCap 35/40`, `Wu 268/500`, `FA 7.02%`) established that **zero hyperparameters changed between `v2` and `v3`**. Swapping to `v44_balanced_v4 + ood288` jumped code exposure `6.43x` (`87 -> 559`) and code+OOD to `26.04%`, cut arithmetic/aggregation/temporal draws `27.1%`, dropped fenced targets `81.9%` (`83 -> 15`), and caused two persistent GenCap regressions (`math_09`, `if_03`) already by step 45 (with `if_04` only temporarily passing at `ckpt90`).

`v4` keeps `v3`'s fresh `r=64 / alpha=128` base initialization and optimizer (`lr=5e-5`, `180` steps, `save=45`, `grad_accum=16`, `--text-rag-only`, `u_shape` 8-doc padding) and applies four targeted, `trial-db`-cleared fixes:

1. **Restore `GenCap >= 37/40` (`HYP-009` compliant):** Load frozen `stage1_r64_text_teacher_v44bal3_v2/checkpoint-90` (`adapter_model.safetensors` SHA-256 `3ab5623408...`) strictly as `--teacher-adapter` (NOT `--init-adapter`) with `--plain-anchor-teacher adapter --plain-anchor-weight 0.45 --plain-anchor-prob 0.50 --plain-anchor-max-new-tokens 96` (`+42.9%` anchor pressure vs `v3`).
2. **Pull FA from `7.02-10.21%` to `<= 5.0%` while preserving `_abs >= 15/30`:** Tighter `--max-abstain-frac 0.01` (`0.833%` effective abstention, `24/2,880` draws), `--anti-refusal-weight 0.25 --anti-refusal-prob 0.75 --anti-refusal-include-access-phrases`, and `--cf-mix-ratio 0` (eliminating `v5_cf_docs_train.jsonl` template overlap).
3. **Bounded Fenced Code + Verified Short-Answer Mix (`7,607` rows, `mix.jsonl` SHA-256 `fbb9a28b9d2c99a061ab191fd92b8e6f9209bc45b8804fad8df21b465831e5d7`):** Start from the `v44_balanced_v4` in-place natural-question fenced enrichment (`1,262` enriched rows + `31` long prose, `seed=516`), drop `351` oversized fenced targets `> 180` UTF-8 bytes (retaining `959` complete bounded fenced targets), and append `474` verified commercial-clean short (`< 9` words) `step2_1_w20_prose_only.jsonl` rows (`305` user + `150` assistant + `19` temporal, remapped with `seed=517`).
4. **Zero-Leakage & Registry Clearance:** `0` prohibited source markers, `0` exact/8-gram eval question overlaps across `5,390` eval queries, `0/40` GenCap prompt overlaps, `0/39,726` locked-corpus doc hits, `12.68%` 8-doc min-ID rate (`HYP-018` PASS), and `trial-db check --model bolt` **PASS** (`config_hash=feffb318d96c0ecb...`).

## Promotion Gates (All on ONE Single Checkpoint)

- **GenCap 192:** `>= 37/40` (track `math_09`, `if_03`, `if_04`, `code_01` diagnostically)
- **Wu 2025 (`500/500, inv=0`, local HF `Qwen/Qwen2.5-14B-Instruct`):** `>= 268/500`, `_abs >= 15/30`, `FA <= 5.0% (<= 23/470)`, `contains_gold >= 191/470`
- **Canonical Locked-120 (`prompt_text_rag`, `256` max tokens):** target `>= 0.320` sym / `>= 0.320` ans / `>= 0.950` abs, `0` invalid citations, `0` unclosed fences
- **Evaluation order:** `checkpoint-90` -> `checkpoint-135` -> `adapter_final` -> `checkpoint-45`

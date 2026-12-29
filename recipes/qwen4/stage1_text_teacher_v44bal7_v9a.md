# Qwen4-35B-A3B Stage-1 Text Teacher v9a (`qwen4_stage1_text_teacher_v44bal7_v9a`)

**Teacher A — Evidence Discrimination (Fresh Base, Priority #1):** 120-step (`1,920`-draw) QSA-10L `r=64/128` Stage-1 Text-RAG teacher trained directly from stock Frozen Base `Qwen/Qwen4-35B-A3B` with exact `6.25%` matched sufficiency negatives (`120` twins), `180` reversible chronological update pairs (`360` draws: `50%` explicit + `50%` symmetric neutral timestamp-swapped), selective `w21_conclusion`, decoupled refusal UL (`0.20 @ 0.50`, P7, off on pairs/code), class-balanced Brier (`0.50`) + token-2 margin (`0.35`) + hard-pos Brier (`0.03`), and frozen-base plain (`0.70/0.85`) + empty (`0.20/0.25`) anchors.

## 1. Exact Schedule & Curriculum (`6 × 320 = 1,920` draws, `save_steps = 20`)

- **Init:** Fresh BF16 `Qwen/Qwen4-35B-A3B`, QSA-10L `r=64/128` (`13,762,560` FP32 params, CPU PLE, FLA GDN, 40-layer MLP checkpointing).
- **Optimizer:** AdamW, `lr = 1.5e-5`, `8`-step warmup, cosine to `0.1x`, `grad_accum = 16`, `max_doc_tokens = 2048`, `max_qa_tokens = 1024`, NL target cap `<= 128` tok, block target cap `<= 272` tok.
- **Per 20-step interval (`320` draws, repeated `6×`):** `60` W21 multi-session, `60` W21 temporal, `20` W21 preference, `14` SS-user + `6` SS-assistant, `5/5/5` multidoc conflicts, `20` sufficient twins + `20` insufficient twins (`1` neg/step = `6.25%`), `30` fwd + `30` rev chronological update pairs (`15` explicit + `15` symmetric neutral), `18` patches + `17` implementations + `10` declarations (`270` code blocks).
- **Decoupled losses:** Refusal UL (`0.20 @ 0.50`, P7) ONLY on ordinary positive NL; bare-EOS (`0.50 @ 1.0`) on all positive cited targets; repeat-cite (`0.35 @ 1.0`) suppressed on multi-citation/comparative targets; `priv_kl = 0.0`.
- **Provenance:** `100% commercial_clean` (`v44_balanced_v7` + `ood288_v7` + `multidoc_conflict_sft_v3`, manifest `3af12fcf...`), zero `#2249` datasets, `0/120` L120 & `0/500` LME 8-gram overlap.

## 2. Launch Command

```bash
PYTHONPATH=$MINDFALL_TRAIN:$HYBRID_CODE:$RUN_DIR python3 $RUN_DIR/teacher.py \
  --model-path $MODEL_DIR \
  --data $DATA_DIR \
  --output-dir $RUN_DIR/train
```

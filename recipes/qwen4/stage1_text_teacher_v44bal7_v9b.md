# Qwen4-35B-A3B Stage-1 Text Teacher v9b (`qwen4_stage1_text_teacher_v44bal7_v9b`)

**Teacher B — Cascade-Style Reasoning Curriculum (Fresh Base, Priority #3):** 160-step (`2,560`-draw) QSA-10L `r=64/128` Stage-1 Text-RAG teacher trained directly from stock Frozen Base `Qwen/Qwen4-35B-A3B` with `47.5%` multi-session (`640`) + temporal reasoning (`576`), `w21_conclusion` disabled globally (preserving evidence-bearing multi-step reasoning), fenced code blocks (`384`), exact `5.0%` matched sufficiency negatives (`128` twins), `128` reversible chronological update pairs (`256` draws: `50%` explicit + `50%` symmetric neutral), decoupled refusal UL (`0.25 @ 0.60`, P13, off on pairs/code), class-balanced Brier (`0.40`) + token-2 margin (`0.25`) + hard-pos Brier (`0.025`), and frozen-base plain (`0.60/0.85`) + empty (`0.15/0.25`) anchors.

## 1. Exact Schedule & Curriculum (`8 × 320 = 2,560` draws, `save_steps = 20`)

- **Init:** Fresh BF16 `Qwen/Qwen4-35B-A3B`, QSA-10L `r=64/128`, `lr = 1.8e-5`, `12`-step warmup, cosine to `0.1x`, `grad_accum = 16`, NL target cap `<= 128` tok, block target cap `<= 272` tok.
- **Per 20-step interval (`320` draws, repeated `8×`):** `80` W21 multi-session, `72` W21 temporal, `20` W21 preference, `16` SS-user + `8` SS-assistant, `4/4/4` multidoc conflicts, `16` sufficient twins + `16` insufficient twins (`1` neg/step except steps `5,10,15,20` = `5.0%`), `16` fwd + `16` rev chronological update pairs (`8` explicit + `8` symmetric neutral), `20` patches + `18` implementations + `10` declarations (`384` fenced code blocks).
- **Decoupled losses:** Refusal UL (`0.25 @ 0.60`, P13) ONLY on ordinary positive NL; bare-EOS (`0.50 @ 1.0`); repeat-cite (`0.35 @ 1.0`, suppressed on multi-cite/comparative targets); `priv_kl = 0.0`.

## 2. Launch Command

```bash
PYTHONPATH=$MINDFALL_TRAIN:$HYBRID_CODE:$RUN_DIR python3 $RUN_DIR/teacher.py \
  --model-path $MODEL_DIR \
  --data $DATA_DIR \
  --output-dir $RUN_DIR/train
```

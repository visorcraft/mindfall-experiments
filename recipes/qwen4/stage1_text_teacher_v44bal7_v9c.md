# Qwen4-35B-A3B Stage-1 Text Teacher v9c (`qwen4_stage1_text_teacher_v44bal7_v9c`)

**Teacher C — Fast Calibration Recovery (`v8/140` Continuation, Priority #2):** 40-step (`640`-draw, ~22–35 min) text-only continuation initialized from **`v8 / checkpoint-140`** (`d81c5259...`, `is_trainable=True`, fresh AdamW, `lr=3e-6`, `save_steps=5`) with exact `7.5%` matched sufficiency negatives (`48` twins), `48` reversible chronological update pairs (`96` draws: `50%` explicit + `50%` symmetric neutral), selective `w21_conclusion`, decoupled refusal UL (`0.05 @ 0.20`, P7, off on pairs/code), class-balanced Brier (`0.65`) + token-2 margin (`0.45`) + hard-pos Brier (`0.03`), and frozen-base plain (`0.75/0.90`) + empty (`0.25/0.35`) anchors (zero `v8` KL).

## 1. Exact Schedule & Curriculum (`2 × 320 = 640` draws, `save_steps = 5`)

- **Init:** `qwen4_stage1_text_teacher_v44bal7_v8 / checkpoint-140` (`d81c5259...`, QSA-10L `r=64/128`, `is_trainable=True`, fresh AdamW, `lr=3e-6`, `4`-step warmup, cosine to `0.1x`).
- **Per 20-step interval (`320` draws, repeated `2×`):** `56` W21 multi-session, `48` W21 temporal, `16` W21 preference, `16` SS-user + `8` SS-assistant, `8/6/6` multidoc conflicts, `24` sufficient twins + `24` insufficient twins (`1` neg/step + `2nd` on steps `5,10,15,20` = `7.5%`), `24` fwd + `24` rev chronological update pairs (`12` explicit + `12` symmetric neutral), `24` patches + `22` implementations + `14` declarations (`120` code blocks).
- **Decoupled losses:** Refusal UL (`0.05 @ 0.20`, P7) ONLY on ordinary positive NL; bare-EOS (`0.50 @ 1.0`); repeat-cite (`0.35 @ 1.0`, suppressed on multi-cite/comparative); `priv_kl = 0.0` (no `v8` KL).

## 2. Launch Command

```bash
PYTHONPATH=$MINDFALL_TRAIN:$HYBRID_CODE:$RUN_DIR python3 $RUN_DIR/teacher.py \
  --model-path $MODEL_DIR \
  --data $DATA_DIR \
  --init-adapter $V8_CKPT140 \
  --output-dir $RUN_DIR/train
```

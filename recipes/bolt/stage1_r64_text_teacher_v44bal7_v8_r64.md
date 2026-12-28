# Bolt E4B Stage 1 | stage1_r64_text_teacher_v44bal7_v8_r64 (Exact 1-Variable `r=64/128` Ablation of `Bolt v8`)

Machine-readable recipe: [stage1_r64_text_teacher_v44bal7_v8_r64.json](stage1_r64_text_teacher_v44bal7_v8_r64.json)

## Clean 1-Variable A/B vs `stage1_r32_text_teacher_v44bal7_v8`
- **Single controlled change:** Raises LoRA capacity from `r=32 / alpha=64` to **`r=64 / alpha=128`** (matching the rank of our highest earlier LongMemEval & GenCap teachers `v2=37/40`, `v3=268/500`, `v5=38/40`).
- **Every other knob 100% identical to `Bolt v8`:**
  - **100.0% `v44_balanced_v7`** (`8,651` post-cap rows, `259` abstentions = `2.99%`), `1,400/1,400` post-pack verbatim blocks (`max=232` tokens incl. EOS), `cap_seed=250`, `seed=57`.
  - Fresh BF16 base init, `--max-abstain-frac 0.03`, `--lr 5e-5` cosine, `225` steps × `16` = `3,600` examples, `save_steps=45`, frozen `v2/ckpt-90` plain anchor (`0.60 / 0.60 / 96`), `--anti-refusal-weight 0.22 --anti-refusal-prob 0.65`, `--anti-bare-cite-eos-weight 0.35`, `--u-shape-pad-gold-rank0-prob 0.125`.
- **Pinned Scripts:** `train_approach2_mongrel_kv_lora.py` `0d060eaa8aa4cb55...`, `memory_protocol.py` `61d8b09eb6d4dfd4...`.
- **`trial-db check --model bolt`:** **`PASS (EXIT=0)`**, `config_hash=d5cb8d4cd485e8414d8bf9406b6cd40ec9a8c251a624cf1b6cae9ca838bde7c6` | Worker: **`colab-g4-2`**.

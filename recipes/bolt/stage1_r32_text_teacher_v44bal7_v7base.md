# Bolt E4B Stage 1 | stage1_r32_text_teacher_v44bal7_v7base (Pure Stock Base Bolt — Zero `v2/ckpt-90`!)

Machine-readable recipe: [stage1_r32_text_teacher_v44bal7_v7base.json](stage1_r32_text_teacher_v44bal7_v7base.json)

## Clean A/B vs `stage1_r32_text_teacher_v44bal7_v7`
- **Single controlled difference:** Removes `--teacher-adapter $TEACHER` (`v2/ckpt-90`) completely and sets **`--plain-anchor-teacher base`**. Both LoRA initialization AND the plain-text GenCap anchor (`weight=0.60, prob=0.60, max_new=96`) come 100% from stock base `NVIDIA-Nemotron-3.5-Bolt-E4B-BF16` via `disable_adapter()` — **zero dependency on legacy `v2/ckpt-90` (`v44_balanced_v3`) anywhere**.
- **All other knobs identical to `stage1_r32_text_teacher_v44bal7_v7`:**
  - Full language attention + MLP LoRA **`r=32 / alpha=64 / dropout=0.05`**, `lr=5e-5` cosine, **`225` steps × `16` grad-accum = `3,600` examples**, `save_steps=45` (`45, 90, 135, 180, 225`), `--text-rag-only`, `fa_5_11_17_23`, `seed=57`.
  - Exact runtime post-cap mix (`12,208` rows, `cap_seed=250`): **`70.09% v44_balanced_v7` (`8,557`) / `14.95% TimeQA` (`1,825`) / `14.96% NoMIRACL` (`1,826`)**, `--max-abstain-frac 0.03` (`366/12,208 = 2.998%`), `--anti-refusal-weight 0.22 --anti-refusal-prob 0.65`, `--anti-bare-cite-eos-weight 0.35`, `--u-shape-pad-gold-rank0-prob 0.125`.
  - Verified `1,400/1,400` post-pack verbatim code blocks (max `232` tokens incl. EOS), `480/480` conflict timestamps, `0` public docs > `2,048` tokens (max `1,949`).
- **Pinned Scripts:** `train_approach2_mongrel_kv_lora.py` `0d060eaa8aa4cb55...`, `memory_protocol.py` `61d8b09eb6d4dfd4...`.
- **`trial-db check --model bolt`:** **`EXIT=2` (`HYP-009` Guard)** | `config_hash=e98151355aab2868d412ff1420094eb81b40611f98636d43e5398e3739192e1f` — flagged because `HYP-009` (`bolt_base_frozen`, `bolt_b8_gold_g_vm2`) recorded that `--plain-anchor-teacher base` pulled toward stock base Bolt's `code_01` failure. Ready for launch on **`npG4-uk5`** as an explicit user-authorized A/B test (`v7base` vs `v7`).

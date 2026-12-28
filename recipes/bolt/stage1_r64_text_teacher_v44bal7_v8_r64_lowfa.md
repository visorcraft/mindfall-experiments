# Bolt E4B Stage 1 | stage1_r64_text_teacher_v44bal7_v8_r64_lowfa (`100% v44_balanced_v7`, Pure Stock Base Bolt, `r=64/128`, `abs_cap=0.015`)

Machine-readable recipe: [stage1_r64_text_teacher_v44bal7_v8_r64_lowfa.json](stage1_r64_text_teacher_v44bal7_v8_r64_lowfa.json)

## Motivation & Changes vs `Bolt v8` (`stage1_r32_text_teacher_v44bal7_v8`)
- `Bolt v8` (`100% v44_balanced_v7`, `r=32/64`, `abs_cap=0.030`, `v2/ckpt-90` anchor) set all-time Bolt records (`ckpt-135`: **`51.20%` Wu**, **`_abs 20/30`**, **`cg 195/470`**, **`L120 0.3229/0.3240`**; `ckpt-180`: **`L120 0.3342/0.3304`**, **zero-shot KV `0.3598/0.3308`**; `ckpt-90`: **`HP500 0.5719 / EM 40.0%`**), missing only **`FA <= 5.0%`** (`7.66%` at `abs_cap=0.030`) and **`GenCap >= 37/40`** (`36/40`).
- `Bolt v7base` vs `Bolt v7` causally proved that pure stock base Bolt (`--plain-anchor-teacher base`, zero `v2/ckpt-90`) beat legacy `v2/ckpt-90` on both `GenCap` (`5/5 36/40` vs `35/35/36/36/35`) and `Wu 2025` (`+0.60pp` ckpt-90, `+1.00pp` ckpt-135).
- **Controlled changes here:**
  1. **100% pure stock base Bolt:** Removes `--teacher-adapter` (`v2/ckpt-90`) completely and sets `--plain-anchor-teacher base` (`weight=0.60, prob=0.60, max_new=96`).
  2. **Low-FA abstention cap:** Tightens `--max-abstain-frac` from `0.030` -> **`0.015`** (`127/8519 = 1.491%`, breakdown `{'w21_nearmiss_abs_twin': 113, 'personal_missing': 14}`, `cap_seed=250`).
  3. **LoRA capacity:** **`r=64 / alpha=128`** (`dropout=0.05`, `lr=5e-5` cosine, `225` steps × `16` = `3,600` examples, `save_steps=45`, `u_shape_pad_gold_rank0_prob=0.125`).
- **Dataset:** **100.0% `v44_balanced_v7`** (`docs_train + ood288_v7 + multidoc_conflict_sft_v3 × 2`), `1,400/1,400` post-pack verbatim blocks (`max 232` tokens incl. EOS).
- **Pinned Scripts:** `train_approach2_mongrel_kv_lora.py` `0d060eaa8aa4cb55...`, `memory_protocol.py` `61d8b09eb6d4dfd4...`.
- **`trial-db check --model bolt`:** `config_hash=0c64f57cb2bc1fb0610ee2c0bd5dec059bade5e251d1e03b159e78308e62d813` (exact dup=`false`, micro-sweep=`false`; only `HYP-009` triggered for `--plain-anchor-teacher base` — explicitly overridden by user based on `v7base > v7` causal proof). Worker: **`npG4-uk7`**.

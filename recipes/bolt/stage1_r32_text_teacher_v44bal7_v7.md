# Bolt E4B Stage 1 | stage1_r32_text_teacher_v44bal7_v7 (70% `v44_balanced_v7` / 15% `TimeQA` / 15% `NoMIRACL`)

Machine-readable recipe: [stage1_r32_text_teacher_v44bal7_v7.json](stage1_r32_text_teacher_v44bal7_v7.json)

## Configuration (Post-Audit `codex` + `mcode` + `grok` Fixed Release)
- **Rank & Schedule:** Fresh BF16 base, full language attention + MLP LoRA **`r=32 / alpha=64 / dropout=0.05`**, `lr=5e-5` cosine, **`225` steps × `16` grad-accum = `3,600` examples**, `save_steps=45` (`45, 90, 135, 180, 225`), `--text-rag-only`, `fa_5_11_17_23`.
- **Exact Runtime Post-Cap Mix (`12208` rows, `cap_seed=250`):**
  - `v44_balanced_v7`: **`8557` rows (`70.09%`)** (`docs_train + ood288_v7 + multidoc_conflict_sft_v3 × 2`)
  - `Time-Sensitive-QA` (100% exact-offset + period-verified answerable): **`1825` rows (`14.95%`)**
  - `NoMIRACL Instruct` (human-qrel English `rel=1` single-passage extracted + strict numeric/token grounding + false-abstention screened): **`1826` rows (`14.96%`)**
- **Abstention & Anti-Refusal:** `--max-abstain-frac 0.03` (`366/12208 = 2.9980%`, breakdown `{"nomiracl_non_relevant_english": 201, "w21_nearmiss_abs_twin": 149, "personal_missing": 16}`), `--anti-refusal-weight 0.22 --anti-refusal-prob 0.65`, `--anti-bare-cite-eos-weight 0.35`.
- **GenCap Anchor & Position Uniformity:** Frozen `v2/ckpt-90` (`37/40` GenCap) plain anchor **`weight=0.60, prob=0.60, max_new=96`**; **`--u-shape-pad-gold-rank0-prob 0.125`** (uniform 1/8 across 8 docs, eliminating `76%` edge bias).
- **Verified Post-Pack Integrity:** `1,400/1,400` cited code bodies survive `_pack_doc_txt_safely` **byte-for-byte verbatim** (0 indentation loss, max `232` tokens incl. EOS); `480/480` conflict rows retain real `valid_from` timestamps; `0` public docs > `2,048` tokens (max `1949`).
- **Pinned Scripts:** `train_approach2_mongrel_kv_lora.py` `0d060eaa8aa4cb55...`, `memory_protocol.py` `61d8b09eb6d4dfd4...`.
- **`trial-db check --model bolt`:** `PASS (EXIT=0)`, `config_hash=ca64deb10593c265d3c5db76f17b0722d0dce7154e57e833ba1ddfa6bf321940` | Worker: **`npG4-uk7`**.

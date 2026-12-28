# Qwen4-35B-A3B Stage-2 MHSP v2 Student v1

[Machine recipe](stage2_mhsp_v2_student_v1.json) · [Parent teacher (v7)](stage1_text_teacher_v44bal7_v7.md)

## Parent Selection (Precommitted Gate)

Locked parent: **`qwen4_stage1_text_teacher_v44bal7_v7 / checkpoint-140`** (used unmerged as both trainable student initialization and frozen privileged clean-support teacher; `disable_adapter()` exposes stock frozen `Qwen/Qwen4-35B-A3B` for general-capability anchors).

- `v8 eval-140` posted `272/500 (54.40%)` Wu (`non_abs 267/470 [56.81%]`, `_abs 5/30 [16.67%]`, `FA 5/470 [1.06%]`), missing the precommitted selection bar (`overall >= 273/500` and `_abs >= 15/30`).
- `v7 eval-140` cleared the bar at `275/500 (55.00%)` Wu (`non_abs 257/470 [54.68%]`, `_abs 18/30 [60.00%]`, `FA 38/470 [8.09%]`, `GenCap-192 37/40`).
- Pinned parent SHAs:
  - `adapter_model.safetensors`: `3fba3726f97063e8fe903d3cc1ec6b8d26491aa684b210226f330871d764e26c`
  - `adapter_config.json`: `eedb07e5b6503a74cf0e9e60c06c397e789c82f8db7bba149c497d6b755b3e17`

## Architecture & Dual-Codec MHSP v2 QAT

- **Scope:** `qsa_10L_r64` (`q_proj, k_proj, v_proj, o_proj`, `r=64`, `alpha=128`, `dropout=0`, layers `[3,7,11,15,19,23,27,31,35,39]`, `13,762,560` trainable params / `80` tensors). All 30 Gated DeltaNet layers, MoE experts, routers, indexers, and CPU-offloaded `layers.1.ple.ple_embedding` (`~41 GB`) remain frozen.
- **MHSP v2 compression boundary (`quantize_qsa_prob=1.0`, `quantize_rec_prob=1.0`):**
  - 10 QSA layers: group-32 FP32 symmetric amax `K4/V8` with `K8/V8` at layer `35` (`HYP-016`, `scale_mode=amax`).
  - 30 GDN recurrent states: bit-exact `int8_g32` (`eval_hybrid_state.py` / `hybrid_state_page.rs`, `60 -> 15.94 MiB`, `3.765×`).
  - Straight-through Two-Pass VJP (`HybridStateVjpController("qwen4", min_trainable_layer_idx=3)`): Pass 0/2 call the trunk without invoking `lm_head`, Pass 1 accumulates detached cotangents across CE/KL + UL branches before a single Pass-2 replay, and asserts all 74 expected core state leaves (`20` KV + `27` recurrent + `27` conv).
  - *Wire caveat:* Rust MHSP wire pages currently serialize `F16`/`Q8_0` KV; mixed-bit `K4/V8 + L35 Q8` KV is simulated numerically alongside the exact `int8_g32` recurrent codec.
- **96GB Blackwell (`npG4-uk8`) memory envelope:** `max_doc_tokens=1280`, `max_qa_tokens=512`, `41 GB` CPU PLE offload, `layer.mlp`-only cache-safe checkpointing (`40` layers), `logits_to_keep=len(target)` on all QA/teacher/UL/anchor tails, KV-cached greedy stock anchors, `AdamW(foreach=False)`, optional `--save-on-cpu`, and automated 2-phase pre-train VRAM admission ramp (`512/256 -> 1280/512`).

## Training Mix & Objective

- **100% commercial-clean stream (`60` updates × `16` = `960` draws: `11` MHSP v2 state + `5` text-RAG per update = `660` state / `300` text):**
  - Base pool (`10,643 -> 10,514` post-`0.020` cap): `1× v44_balanced_v7` + `+1× w21_{multisession_agg,temporal_reasoning}` (`2×` total each) + `3× personamem_dev` (`108`) + `1× ood288_v7` + `3× multidoc_conflict_sft_v3` (`720`).
  - Deterministic stream negative quota: `17/960 (1.77%)` (`15` `w21_nearmiss_abs_twin` + `2` `personal_missing`, `0` CF negatives).
  - Counterfactual pairs (`10%` = `48` pairs = `96` rows on state slots): `cf428` (`v5_cf_docs_train.jsonl`, sorted-key SHA `4ce664a1...`, `v5_cf_bank.jsonl.gz` strictly filtered to `split == "train"` [`4,800/7,500`], `0` dev/eval rows, `0` abstentions, independently permuted 5-digit `[mem:\d{5}]` IDs).
  - Preserves `v8`'s `1,400/1,400` verbatim blocks (`149` leading whitespace, `0` dropped), `275` patch / `202` implementation prompt alignments (`0` 8-gram overlap with Locked-120 & LongMemEval-S), and concise answer-first `w21` conclusions.
- **Losses & Schedule:**
  - `lr=4e-6`, `4`-step linear warmup + cosine decay to `0.1×`, `weight_decay=0.01`, `clip_grad_norm=1.0`, `save_steps=10` (`checkpoint-10..60` student adapter + atomic `resume.pt`).
  - Weighted CE (`block_ce=1.35`, `block_sym=4.0`, `block_onset=8×1.5`, `memory_ce=1.2` on 9-source focus).
  - **`HYP-031` refusal-filtered `privileged_clean_support_kl = 0.35`** (body tokens only, `teacher_refusal_prob_cutoff=0.15` on token `40` + `[40, 4021]` onset argmax guard).
  - **`HYP-036` 13-prefix mean per-token softplus refusal UL (`0.80`)** + `bare_eos=0.50` + `repeat_cite=0.35` (all 13 boundaries verified on pinned Qwen4 `tokenizer-compat`, `EOS=248046`).
  - Frozen stock base `plain_anchor` (`0.85/0.60/96`) + `empty_anchor` (`0.35/0.25/96`) via `disable_adapter()`.

## Verification & Promotion

- `py_compile` (`student.py`, `suite.py`): **PASS**.
- Full CPU replay (`--cpu-replay`, both with and without explicit Qwen4 `tokenizer-compat`): **PASS** (`10,514` post-cap base, `960` draws [`660` state / `300` text, `96` CF, `17` negs], `1,400/1,400` verbatim blocks, `13/13` prefix boundaries, `0/0` Locked/LME 8-gram overlap, step-30 resume exact across `480` draws).
- Analytical gradient probe (`10/10` terms incl. `HYP-031` filter boundary/zero-grad): **PASS** (`max_err=4.66e-9`).
- Bit-exact `int8_g32` recurrent codec + QSA layer-35 `K8/V8` dispatch + `suite.py` 3-arm isolation (`prompt_text_rag`, `mhsp_k4v8_l35q8`, `mhsp_v2_k4v8_l35q8_rec8`): **PASS**.
- Miniature 4-layer `Qwen4MoeForCausalLM` Two-Pass VJP + MHSP v2 STE parity (including 2-QSA downstream GDN recurrent cotangent + `lm_head` zero-call hook + KV-cached anchor parity): **PASS** (`max_STE_err=9.31e-10`).
- Live `./target/release/trial-db check --model qwen4_35b`: **PASS (`EXIT=0`)**, `passed=true`, `exact_duplicate=false`, `micro_sweep_blocked=false`, `retired_violations=[]`.

### Pinned Identifiers

- `config_hash=f6f664a143680d6d86785553b6cac0266e65c5d2074508c41a59d3212f24eff6`
- `student.py` SHA-256: `4c265bd899ac790f6982a456b99496aaf906a615deda240680f6016a469248a0`
- `suite.py` SHA-256: `680211d370cb378898ed40d47d0a4756f45d6d3f0bae6df02ec922ba9a18fe97`
- `cf_provenance.json` SHA-256: `2ed742cd1bcd2e1ec509628d1a6b3ac5451d49ea8878f81ade5776922cdfe28d`
- `stage2_mhsp_v2_student_v1.json` SHA-256: `d736c5406d30f2f9a36d1b52d221424d771a319837b67e4bc1ff810509300962`

### Launch & Verification Commands

```bash
python3 -m py_compile "$RUN_DIR/student.py" "$RUN_DIR/suite.py"
PYTHONPATH="$MINDFALL_TRAIN:$QWEN4_RUNTIME" "$PYTHON" "$RUN_DIR/student.py" \
  --data "$DATA_DIR" --model-path "$MODEL_DIR" \
  --init-adapter "$V7_CKPT140_DIR" \
  --cf-provenance "$RUN_DIR/cf_provenance.json" \
  --output-dir "$OUT_DIR"
```

# Bolt E4B Stage-2 MongrelKV student from the v44 balanced v4 rank-64 teacher

Train one fresh rank-16 adapter on unrotated `nvidia/NVIDIA-Nemotron-3.5-Bolt-E4B-BF16`. The frozen [Stage-1 v3 teacher](stage1_r64_text_teacher_v44bal4_v3.md) supplies clean-support targets only during training. The [JSON recipe](stage2_student_from_r64_v44bal4_v3.json) contains the same trainer arguments, CPU calibration and executable audit. Student GPU results are pending.

## Teacher selection

Stage 1 finished 180 updates in 32.5 minutes with final loss 0.0200. Its audit matched cumulative abstentions of 6, 13, 22 and 30, with 559 code draws, 191 OOD draws, 1,445 padded examples and zero packing or length skips. The teacher recipe records three runtime cap skips. H200 evaluations at steps 90, 45, 180 and 135 are pending. Export `TEACHER` as the winning v3 adapter directory and `TEACHER_WEIGHTS_SHA256` as its independently recorded lowercase digest. Use the selected run's verified artifact manifest. The checkpoint-45 tokenizer used for CPU replay does not select the teacher.

The earlier v44 balanced v3 sibling reached 260/500 at step 90 (zero invalid, 20/30 _abs, 7.87% FA, 37/40 GenCap), up 22 questions after restoring padding and lowering the cap. Its step 180 reached 252/500 and 37/40. Keep the v4 main, OOD and conflict data matched to the new teacher. Stage 2 selects paired scenarios from the same v5 train source and bank. Stage 1 used the full source at 0.05.

## Training decisions

* Keep FA4 with L23 Q8 and L5/11/17 Q4. FA4 scored 236/500 versus FA5 at 223/500. The separate 224 versus 201 comparison also changed rank and route mix. Peak rates are 5e-6 for ordinary parameters, 5e-5 for global attention and 1.25e-5 for L23 K/V. Uniform 5e-5 at rank 32 lost math_09 and reached 35/40 GenCap. Keep both anchors on the frozen base. Raising plain weight from 0.10 to 0.25 previously cost ten correct answers without improving GenCap.
* The direct v4 student reached 232/500, 20/30 _abs, 10.43% FA and 35/40 GenCap. Canonical Locked-120 symF1 rose from 0.1192 to 0.2057 (+72.6%). Track formal_papers (0.310/0.337) and git_evolution (0.238/0.329) and review swe_locked_eval separately given its low 0.0541 score.
* Use clean-support KL at 0.10 on eligible answerable KV rows. The teacher sees required blocks while the student sees the noisy pack. Token masking and cross-entropy fallback depend on model logits. Leave full-document KL, same-path KL, both P10b losses and abstention Brier loss off.

## Preflight

Run the blocks in one Bash shell with the three required environment variables exported. Use a single BF16 GPU with PEFT and Gemma 4 support. Place Mindfall, the base model, the dense retriever and datasets under `ROOT` as below. Preserve upstream licenses and attribution from the manifest. The separately staged Unseen script and legacy diagnostic checkpoints are needed for evaluation only. Hash stored bytes before decompression.

```bash
set -euo pipefail
: "${ROOT:?Set ROOT to the worker root}"
T="$ROOT/mindfall/train"
D="$ROOT/data"
V="$D/v44_balanced_v4"
B="$ROOT/models/bolt_e4b_bf16"
R="$ROOT/ckpts/p2_retriever"
L="$D/longmemeval_s_cleaned.json"
OUT="$ROOT/runs/stage2_student_from_r64_v44bal4_v3"
U="$ROOT/code_s21/eval_unseen_ood_templates.py"
PAIRS="$OUT/cf428.jsonl"
: "${TEACHER:?Export the selected Stage-1 v3 adapter directory}"
: "${TEACHER_WEIGHTS_SHA256:?Export its verified weights digest}"
[[ "$TEACHER_WEIGHTS_SHA256" =~ ^[0-9a-f]{64}$ ]] || exit 1
export TEACHER TEACHER_WEIGHTS_SHA256
test "$(git -C "$ROOT/mindfall" rev-parse HEAD)" = "70fc3fb090145755c9c881dc0f1d63a71aac046c"
test -f "$B/config.json"
test -d "$R"
(cd "$TEACHER" && printf '%s  adapter_model.safetensors\n' "$TEACHER_WEIGHTS_SHA256" | sha256sum --check -)
(cd "$TEACHER" && sha256sum --check - <<'SHA'
29a2d59e732f0479fe478306233fc5a1bc115c6d257e22677e21d4cc698fd1f9  adapter_config.json
cc8d3a0ce36466ccc1278bf987df5f71db1719b9ca6b4118264f45cb627bfe0f  tokenizer.json
SHA
)
(cd "$B" && sha256sum --check - <<'SHA'
cc8d3a0ce36466ccc1278bf987df5f71db1719b9ca6b4118264f45cb627bfe0f  tokenizer.json
SHA
)
(cd "$D" && sha256sum --check - <<'SHA'
af971c0f1effac90e8ccb7dc20d655784ac1889e7a3a011e7ac27836b5af369c  v44_balanced_v4/p4_approach1_sft_v44_balanced_v4_docs_train.jsonl.gz
93602fa8d581d29189d74442e04f249304f5773fdcf3fccfb7dd467bf4c32605  v44_balanced_v4/ood288.jsonl
1df78ad39bec9a91b44852113d6bb801c292f16cedf797659cb977fe5d048e8e  v44_balanced_v4/multidoc_conflict_sft_v2.jsonl
2dcab8ff90b19d060cbff59c5efbd49c08da454e21a8f83ffda2839d2995ced5  v5_data/v5_cf_docs_train.jsonl
89b7d962e6895dd16b6d13f55a83cc9227b6b97f5105c347face22b4b239c76f  v5_data/v5_cf_bank.jsonl.gz
d6f21ea9d60a0d56f34a05b609c79c88a451d2ae03597821ea3d5a9678c3a442  longmemeval_s_cleaned.json
69604ff19d292c09c337d9059386c50b0808580ac697bdf5731942a99aaad2c8  v44_balanced_v4/v44_balanced_v4_manifest.json
90403d56f244066b08e4e0fac7e32bac3ab3554eb0901d151b3a3e14cfe8d8f7  locked_120_chat.jsonl
0823d830794920d12d8bba318403551377ab97e12b2880949f3ea068c8e332ca  locked_120_rust_tiered_v1.jsonl
a63c6707e0de14fe54b6d0e95a300e13bb9002d551039fe3e601c9cbb20a77ed  v5_data/v5_cf_eval_same_dist.jsonl
7d5d81f748cee21620266b7fe6a6b6caf20bf0fb753ced9b4701125a73d8212f  v5_data/v5_cf_eval_ood_format.jsonl
a896ba53d77183144be607869e531b911b7ef34b463fc6da2bdeddffca681d99  hotpotqa_500.jsonl
bc5dbee14189f2064b1ec5f9030f2e1fcf1fd99dc69c8e8ecff6353e4a182526  p2_locked_eval_v1_corpus.jsonl.gz
SHA
)
(cd "$ROOT" && sha256sum --check - <<'SHA'
d2ce5780fd885e28bad632391604b044c9c98e6ff1823b4ca26fc62afa175ce7  code_s21/eval_unseen_ood_templates.py
630051f6927d2e7b94840601df3898182883d41d8e3b93806052a4ef2bbd283c  ckpts/p53c/out/pocket_emulator_384.pt
ba5d2d48d933fa8d31e40ef5bbee28ae0bf0145e03db4efea496bdbfe6338e88  ckpts/v62/out/span_reader_v61.pt
5f49feb46b649763bc8b95620e4faf32c6ec621cf4bf98a5715543fb83f65fba  mindfall/train/train_approach2_mongrel_kv_lora.py
SHA
)
python "$U" --mindfall-dir "$ROOT/mindfall" --self-test
mkdir -p "$ROOT/runs"
mkdir "$OUT"
```

## Prepare paired counterfactuals

Use the supplied 288 OOD twin pairs (576 raw QA rows). Select 428 training scenarios by SHA-256 of scenario ID and retain both conditions in source order. The trainer shuffles individual rows. At 0.115 it repeats 250 rows to reach round(8,509 × 0.115 / 0.885) = 1,106 CF entries. The 8,509 SFT rows comprise 7,453 main, 576 OOD and twice the 240 conflict rows.

```bash
python - "$D/v5_data/v5_cf_docs_train.jsonl" "$PAIRS" <<'PY'
import hashlib, json, sys
from pathlib import Path
rows = [json.loads(line) for line in Path(sys.argv[1]).read_text().splitlines()]
ids = sorted({r["scenario_id"] for r in rows}, key=lambda x: hashlib.sha256(x.encode()).digest())[:428]
pairs = [r for r in rows if r["scenario_id"] in ids and r["condition"] in ("current_a", "override_b")]
assert len(pairs) == len({(r["scenario_id"], r["condition"]) for r in pairs}) == 856
assert all(r["split"] == "train" for r in pairs)
with open(sys.argv[2], "x", encoding="utf-8") as f:
    for r in pairs:
        print(json.dumps(r, sort_keys=True), file=f)
PY
(cd "$OUT" && sha256sum --check - <<'SHA'
4ce664a1f07a150bdaa128eb4e54e0de3139252a6f488eb38e41cfc64bcc13ab  cf428.jsonl
SHA
)
```

## Train Bolt

Use one process on one GPU. AdamW uses eight warmup steps and cosine decay toward 10% of peak. The scope selects KV layers. LoRA covers language attention and MLP projections. Quantize layer 23 at eight bits and 5, 11 and 17 at four bits on every KV example.

```bash
python -u "$T/train_approach2_mongrel_kv_lora.py" \
  --model "$B" --scope fa_5_11_17_23 --bf16 --seed 216 \
  --train-data "$V/p4_approach1_sft_v44_balanced_v4_docs_train.jsonl.gz" "$V/ood288.jsonl" \
  --extra-sft-jsonl "$V/multidoc_conflict_sft_v2.jsonl" --extra-sft-upsample 2 \
  --cf-train-data "$PAIRS" \
  --cf-bank-data "$D/v5_data/v5_cf_bank.jsonl.gz" --cf-mix-ratio 0.115 --cf-unlikelihood-weight 0.10 \
  --text-rag-mix-ratio 0.25 --require-document-memory --max-abstain-frac 0.015 \
  --quantize-kv-prob 1.0 --quantize-kv-layer-bits 23:8,5:4,11:4,17:4 \
  --max-doc-tokens 2048 --max-qa-tokens 1024 --use-eval-packer \
  --doc-pack-order u_shape --doc-pack-order-prob 0.9 --u-shape-pad-distractors-to 8 \
  --u-shape-pad-prob 0.85 --u-shape-pad-gold-rank0-prob 0.85 \
  --lora-r 16 --lora-alpha 32 --lora-dropout 0.05 \
  --teacher-adapter "$TEACHER" --privileged-clean-support-kl-weight 0.10 \
  --max-steps 150 --save-steps 30 --grad-accum-steps 16 --fill-grad-accum \
  --lr 5e-6 --warmup-ratio 0.05 --weight-decay 0.01 --grad-clip 1.0 --global-attn-lr-mult 10 --l23-kv-lr-scale 0.25 \
  --plain-anchor-weight 0.10 --plain-anchor-prob 0.35 --plain-anchor-teacher base \
  --empty-anchor-weight 0.25 --empty-anchor-base-teacher --anchor-prob 0.35 \
  --symbol-loss-weight 3.5 --anti-bare-cite-eos-weight 0.35 --anti-bare-cite-cf-prob 0.30 \
  --anti-refusal-weight 0.15 --anti-refusal-prob 0.75 --anti-refusal-include-access-phrases \
  --teacher-kl-weight 0 --p10b-distill-logit-weight 0 --p10b-distill-attn-weight 0 \
  --w20-abstention-brier-weight 0 --output-dir "$OUT" 2>&1 | tee "$OUT/train.log"
```

## CPU replay and acceptance

The pinned trainer parser accepted the command with abbreviation disabled. Replay used the v3 checkpoint-45 Bolt tokenizer, seed 216, cap seed 409, trainer dataset builder, document packing, forbidden-token resolution and window tracker. Text occupies slots 4, 8, 12 and 16. Counts assume finite losses, a full 48-entry plain cache and no discarded windows. Both caps had zero packing or length skips.

Choose **0.015** to reduce false abstention pressure while retaining 34 labeled refusals (1.42%, ceiling 36). From 339 abstentions in 9,615 rows the pool cap removes 198, leaving 141 in 9,417. At 0.020 it removes 150, leaving 189 in 9,465. The running cap then skips seven versus ten. The lower cap also retains 22 more OOD examples and eight more code examples. At weight 0.15 with access phrases enabled, increasing probability from 0.50 to 0.75 raises refusal-prefix applications from 1,180 to 1,794 at the chosen cap and from 1,192 to 1,812 at 0.020. Keep the direct student's 0.15 × 0.75 setting to increase answerable coverage without raising per-example weight. Only GPU evaluation can establish the FA and _abs tradeoff.

Each table is cumulative. Every OOD draw resolves at least one forbidden token position. Count one CF unlikelihood application per such row across both routes (101 KV and 54 text at step 150). The v5 loader drops forbidden values, so paired CF rows contribute zero. Count completed A/B scenarios once by ID. Both KV means each side appeared on KV. Padding reached eight chunks before ordering. Clean candidates precede model-dependent masking and fallback.

### Selected cap 0.015

| step | draws | skips | kept | kv | text | abstain | abstain_kv | git | swe | symbol | code | padded | reordered |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 30 | 483 | 3 | 480 | 360 | 120 | 6 | 4 | 23 | 42 | 21 | 86 | 217 | 348 |
| 60 | 963 | 3 | 960 | 720 | 240 | 13 | 9 | 53 | 80 | 45 | 178 | 451 | 683 |
| 90 | 1447 | 7 | 1440 | 1080 | 360 | 19 | 14 | 78 | 113 | 74 | 265 | 675 | 1022 |
| 120 | 1927 | 7 | 1920 | 1440 | 480 | 25 | 18 | 105 | 139 | 113 | 357 | 902 | 1365 |
| 150 | 2407 | 7 | 2400 | 1800 | 600 | 34 | 25 | 130 | 169 | 146 | 445 | 1140 | 1714 |

| step | ood | cf_ul | ul_kv | cf | current_a | override_b | complete_ab | both_kv | anti_refusal | plain | empty | clean_candidates |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 30 | 26 | 26 | 15 | 60 | 33 | 27 | 3 | 1 | 367 | 161 | 133 | 294 |
| 60 | 54 | 54 | 35 | 117 | 59 | 58 | 11 | 4 | 734 | 323 | 280 | 591 |
| 90 | 89 | 89 | 58 | 170 | 86 | 84 | 14 | 7 | 1100 | 504 | 426 | 887 |
| 120 | 130 | 130 | 87 | 219 | 112 | 107 | 25 | 12 | 1452 | 656 | 585 | 1176 |
| 150 | 155 | 155 | 101 | 279 | 133 | 146 | 34 | 19 | 1794 | 849 | 725 | 1465 |

### Calibration only at 0.020

| step | draws | skips | kept | kv | text | abstain | abstain_kv | git | swe | symbol | code | padded | reordered |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 30 | 484 | 4 | 480 | 360 | 120 | 6 | 5 | 24 | 34 | 30 | 88 | 224 | 332 |
| 60 | 965 | 5 | 960 | 720 | 240 | 17 | 12 | 41 | 68 | 58 | 167 | 432 | 693 |
| 90 | 1446 | 6 | 1440 | 1080 | 360 | 27 | 19 | 70 | 102 | 85 | 257 | 656 | 1045 |
| 120 | 1926 | 6 | 1920 | 1440 | 480 | 37 | 24 | 95 | 130 | 121 | 346 | 898 | 1414 |
| 150 | 2410 | 10 | 2400 | 1800 | 600 | 46 | 31 | 124 | 157 | 156 | 437 | 1130 | 1751 |

| step | ood | cf_ul | ul_kv | cf | current_a | override_b | complete_ab | both_kv | anti_refusal | plain | empty | clean_candidates |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 30 | 25 | 25 | 20 | 71 | 40 | 31 | 2 | 1 | 354 | 172 | 154 | 284 |
| 60 | 46 | 46 | 36 | 125 | 64 | 61 | 7 | 4 | 703 | 341 | 293 | 575 |
| 90 | 73 | 73 | 56 | 174 | 90 | 84 | 15 | 8 | 1080 | 503 | 429 | 871 |
| 120 | 94 | 94 | 67 | 217 | 110 | 107 | 23 | 14 | 1445 | 660 | 585 | 1178 |
| 150 | 133 | 133 | 97 | 271 | 135 | 136 | 33 | 21 | 1812 | 845 | 722 | 1456 |

### Post-training audit

Check every field available in the intermediate summaries and the final source and application counts below. Intermediate summaries omit per-source, padding and UL counters. Pair identities and UL route splits are replay diagnostics. Step 150 saves as `adapter_final` with the run-level `train_summary.json`. Stop on drift.

```bash
python - "$OUT" <<'PY'
import json, math, os, sys
from pathlib import Path
if not __debug__:
    raise SystemExit("Enable Python assertions")
out = Path(sys.argv[1])
def read(name):
    return json.loads((out / name).read_text())
s = read("train_summary.json")
expected_hashes = {'cf_bank_data': ['89b7d962e6895dd16b6d13f55a83cc9227b6b97f5105c347face22b4b239c76f'],
 'cf_train_data': ['4ce664a1f07a150bdaa128eb4e54e0de3139252a6f488eb38e41cfc64bcc13ab'],
 'extra_sft_jsonl': ['1df78ad39bec9a91b44852113d6bb801c292f16cedf797659cb977fe5d048e8e'],
 'nearmiss_prose_qa_jsonl': [],
 'train_data': ['93602fa8d581d29189d74442e04f249304f5773fdcf3fccfb7dd467bf4c32605',
                'af971c0f1effac90e8ccb7dc20d655784ac1889e7a3a011e7ac27836b5af369c']}
for step, abstain in [(30, 6), (60, 13), (90, 19), (120, 25), (150, 34)]:
    c = s if step == 150 else read(f"checkpoint-{step}/checkpoint_summary.json")
    assert c["steps" if step == 150 else "step"] == step
    assert c["kept_abstain"] == abstain and c["max_abstain_frac"] == 0.015
    assert c["committed_kv_microbatches"] == 12 * step and c["committed_text_rag_microbatches"] == 4 * step
    assert c["discarded_nonfinite_windows"] == c["discarded_incomplete_windows"] == 0
    assert c["scope"] == "fa_5_11_17_23" and c["quantize_kv_layer_bits"] == "23:8,5:4,11:4,17:4"
    assert c["quantize_kv_bit_counts"] == {"mixed_explicit": 12 * step}
    assert c["base_vo_fingerprint"]["vo_basis_sha256"] == "48014588a71e62d230d75a1c348d3d2c6a950a74599569ef61ef48b4da70ba99"
    assert {k: sorted(v.values()) for k, v in c["data_file_sha256"].items()} == expected_hashes
assert Path(s["teacher_adapter"]).resolve() == Path(os.environ["TEACHER"]).resolve()
assert s["teacher_adapter_weights_sha256"] == os.environ["TEACHER_WEIGHTS_SHA256"]
assert s["teacher_adapter_config_sha256"] == "29a2d59e732f0479fe478306233fc5a1bc115c6d257e22677e21d4cc698fd1f9"
assert [s[k] for k in ("lora_r", "lora_alpha", "lr", "global_attn_lr_mult", "l23_kv_lr_scale")] == [16, 32, 5e-6, 10, 0.25]
assert s["text_rag_mix_ratio"] == 0.25 and s["grad_accum_steps"] == 16 and s["fill_grad_accum"]
assert s["teacher_kl_weight"] == s["p10b_distill_logit_weight"] == s["p10b_distill_attn_weight"] == s["w20_abstention_brier_weight"] == 0
assert s["privileged_clean_support_kl_weight"] == 0.10 and 0 < s["privileged_clean_support_kl_applied"] <= 1465
assert s["long_context_equiv_d_len"] > 512 and 0.995 <= s["long_context_equiv_cos"] <= 1.000001
assert [s[k] for k in ("pre_cap_total", "pre_cap_abstain", "dropped_abstain", "post_cap_total", "post_cap_abstain")] == [9615, 339, 198, 9417, 141]
assert s["total_sampled"] == 2407 and s["total_kept"] == 2400 and s["kept_abstain"] == 34
assert s["skip_reasons"] == {"abstain_cap_exceeded": 7}
assert s["effective_cf_ratio"] == round(279/2400, 6) and s["effective_abstain_ratio"] == round(34/2400, 6)
k = s["kept_by_source"]
assert k == {'cf:current_a': 133,
 'cf:override_b': 146,
 'git_evolution': 130,
 'multidoc_conflict_latest': 43,
 'multidoc_override_distractor': 37,
 'multidoc_temporal_session': 28,
 'personal_aggregate': 145,
 'personal_duration': 163,
 'personal_missing': 3,
 'personal_preference': 161,
 'personal_sum': 162,
 'personal_update': 148,
 'personamem_dev': 12,
 'step2_ood_prior_override': 155,
 'swe_resolution': 169,
 'v4_exact_symbol_copy': 146,
 'w21_knowledge_update': 59,
 'w21_multisession_agg': 195,
 'w21_nearmiss_abs_twin': 31,
 'w21_nearmiss_pos_twin': 74,
 'w21_personal_preference': 59,
 'w21_temporal_reasoning': 201}
assert [k[x] for x in ("git_evolution", "swe_resolution", "v4_exact_symbol_copy")] == [130, 169, 146]
assert k["cf:current_a"] == 133 and k["cf:override_b"] == 146
assert k["step2_ood_prior_override"] == s["cf_unlikelihood_applied"] == 155 and s["cf_unlikelihood_weight"] == 0.10
assert s["u_shape_padded_applied"] == 1140 and s["mean_u_shape_padded_chunks"] == 8
assert s["doc_pack_order_applied"] == 1714 and s["doc_pack_order"] == "u_shape"
assert s["anti_refusal_include_access_phrases"] and s["anti_refusal_weight"] == 0.15 and s["anti_refusal_prob"] == 0.75
assert s["anti_refusal_applied"] == 1794
assert s["plain_anchor_cache_size"] == 48 and s["plain_anchor_teacher"] == "base" and s["empty_anchor_base_teacher"]
assert s["plain_anchor_weight"] == 0.10 and s["empty_anchor_weight"] == 0.25
assert s["plain_anchor_applied"] == 849 and s["empty_anchor_applied"] == 725
assert all(math.isfinite(s[x]) for x in ("final_loss", "mean_privileged_clean_support_kl", "mean_plain_anchor_kl", "mean_empty_anchor_kl"))
print("Stage-2 training audit passed")
PY
```

## Evaluate every saved adapter

Start with step 150, then 120 and 90. Run 60 and 30 for comparison. Use the shipped KV arm for full LongMemEval-S and the official Wu et al. (ICLR 2025) HF judge. Keep fresh directories for every evaluation.

Suite 1 defaults select just four conditions present in these manifests. The inline launcher expands the condition list for this process only. Require 100 matched scenarios × 12 conditions per split. Use the compatibility override only with the hashed legacy untagged pocket and reader above. Report arm1 unguarded separately. Arms 2 and 3 are front-gated standalone KV (BF16 and INT8), and arm4 adds the literal channel. The Suite 1 runner has no mixed-bit arm. Unseen OOD tests unguarded BF16 and shipped mixed bits.

```bash
for CKPT in adapter_final checkpoint-120 checkpoint-90 checkpoint-60 checkpoint-30; do
  A="$OUT/$CKPT"
  E="$OUT/eval/$CKPT"
  mkdir -p "$OUT/eval"
  mkdir "$E"
  python "$T/eval_longmemeval_s.py" --model "$B" --adapter-path "$A" \
    --dataset-path "$L" --retriever-dir "$R" --arms mongrel_kv_l23q8_restq4 \
    --scope fa_5_11_17_23 --pack-order u_shape --top-k 8 --max-doc-tokens 2048 \
    --max-new-tokens 128 --max-examples 0 --seed 42 --bf16 --output-dir "$E/lme"
  python "$T/eval_longmemeval_s.py" --dataset-path "$L" \
    --judge-predictions "$E/lme/longmemeval_s_traces.jsonl" --judge-backend hf \
    --judge-model Qwen/Qwen2.5-14B-Instruct --judge-arms mongrel_kv_l23q8_restq4 \
    --judge-baseline-arm mongrel_kv_l23q8_restq4 --bf16 --output-dir "$E/judge"
  python "$T/eval_general_capability.py" --model "$B" --adapter-path "$A" \
    --label "$CKPT" --max-new-tokens 192 --bf16 --out-dir "$E/gencap"
  python "$T/approach2_p57_dual_channel.py" --model "$B" --adapter-path "$A" \
    --scope fa_5_11_17_23 --locked-eval "$D/locked_120_chat.jsonl" \
    --corpus "$D/p2_locked_eval_v1_corpus.jsonl.gz" --retriever-dir "$R" \
    --retrieval-manifest "$D/locked_120_rust_tiered_v1.jsonl" \
    --locked-top-k 8 --locked-max-doc-tokens 2048 --locked-max-new-tokens 256 \
    --suite2-chat-template --suite2-pack-order u_shape --suite2-constrain-citations \
    --suite2-fast-arms --suite2-skip-int8 --suite2-layer-bits l23q8_restq4=23:8,5:4,11:4,17:4 \
    --bf16 --suite2-only --output-dir "$E/locked120"
  python -c "
import sys
sys.path.insert(0, sys.argv.pop(1))
import approach2_p57_dual_channel as p
args = p.build_arg_parser().parse_args()
p.DEFAULT_EVAL_CONDITIONS = tuple(sorted({r['condition'] for r in p.iter_jsonl(p.Path(args.eval_same))}))
assert len(p.DEFAULT_EVAL_CONDITIONS) == 12
p.run_p57(args)" \
    "$T" --model "$B" --adapter-path "$A" --scope fa_5_11_17_23 \
    --pocket-ckpt "$ROOT/ckpts/p53c/out/pocket_emulator_384.pt" \
    --reader-ckpt "$ROOT/ckpts/v62/out/span_reader_v61.pt" --allow-unmatched-pocket \
    --eval-same "$D/v5_data/v5_cf_eval_same_dist.jsonl" --eval-ood "$D/v5_data/v5_cf_eval_ood_format.jsonl" \
    --bank-data "$D/v5_data/v5_cf_bank.jsonl.gz" --max-scenarios 100 --seed 42 \
    --abstain-threshold 0.50 --bf16 --output-dir "$E/suite1"
  python "$T/eval_external_public_suite.py" --eval --benchmark hotpotqa \
    --manifest "$D/hotpotqa_500.jsonl" --model "$B" --adapter-path "$A" --retriever-dir "$R" \
    --arms prompt_text_rag,mongrel_kv_l23q8_restq4 --scope fa_5_11_17_23 --pack-order u_shape \
    --top-k 8 --max-doc-tokens 2048 --max-new-tokens 128 --max-examples 500 \
    --checkpoint-every 50 --n-boot 2000 --bf16 --seed 42 --output-dir "$E/hp500"
  python "$U" --mindfall-dir "$ROOT/mindfall" --model "$B" --adapter-path "$A" \
    --scope fa_5_11_17_23 --kv-quant both --seed 20261227 --output "$E/unseen.json"
done
```

## Promotion gates

Carry over the reference Wu25 floor of 247/500, **500/500 valid and inv=0**, _abs ≥9/30, FA ≤5% (at most 23/470) and GenCap ≥36/40. Require canonical Locked-120 ansF1 ≥0.315 and symF1 ≥0.3293 on the same checkpoint. Compare HP500 answer F1, EM and retrieval coverage for both arms. No HP500 score floor was specified.

Require all 12 conditions on both Suite 1 splits. Check the built-in P5.7 verdict for each standalone arm, including current and override ≥0.90, strict paired swap ≥0.85, memory-off equivalence, boundary leaks and both defense-in-depth checks. Inspect per-condition leaks. Require both strict Unseen verdicts. Reject partial or invalid runs and rerun affected evaluations in fresh directories.

```bash
python - "$OUT/eval" "$L" <<'PY'
import json, sys
from pathlib import Path
ids = {x["question_id"] for x in json.load(open(sys.argv[2]))}
kv = "mongrel_kv_l23q8_restq4"
eligible = []
for name in ("adapter_final", "checkpoint-120", "checkpoint-90", "checkpoint-60", "checkpoint-30"):
    e = Path(sys.argv[1]) / name
    def read(path):
        return json.loads((e / path).read_text())
    cfg = read("lme/longmemeval_s_report.json")["run_config"]
    assert cfg["retriever_sha256"] == "a483def1e943f03202ca710a1ac1da7b5c855ad6bec539ef9bbf39978ee7203f"
    rows = [json.loads(line) for line in (e / "judge/longmemeval_judge_traces.jsonl").open()]
    assert len(rows) == len(ids) == 500 and {r["question_id"] for r in rows} == ids
    assert sum(r["is_abstention"] for r in rows) == 30
    j = read("judge/longmemeval_judge_report.json")["arms"][kv]
    assert j["n"] == j["n_valid_judgments"] == 500 and j["judge_invalid_count"] == 0
    g = read("gencap/general_capability_results.json")
    locked = read("locked120/p57_dual_channel_report.json")
    suite = read("suite1/p57_dual_channel_report.json")
    hp = read("hp500/external_suite_report.json")
    u = read("unseen.json")
    assert cfg["adapter_sha256"] and all(x["adapter_sha256"] == cfg["adapter_sha256"]
        for x in (g, locked, suite, hp["run_config"], u["adapter"]))
    assert g["total"] == 40 and hp["summary"]["n_evaluated"] == 500
    assert hp["run_config"]["retriever_sha256"] == cfg["retriever_sha256"]
    assert all(hp["summary"]["arms"][a]["n"] == 500 for a in (kv, "prompt_text_rag"))
    l = locked["suite2_locked_120_chat"]
    a = l["arms"]["locked_arm5_mongrel_kv_fa_5_11_17_23_l23q8_restq4"]
    assert l["use_chat_template"] and a["n_queries"] == a["n_answer_scored"] == 120 and a["n_symbol_scored"] == 56
    passed = []
    for arm in ("arm2_front_gated_mongrel_kv_top17_23_bf16", "arm3_front_gated_mongrel_kv_top17_23_int8"):
        for split in ("same_dist", "ood_format"):
            m = suite["suite1_counterfactual_did"][split][arm]
            c = m["conditions_v6_strict"]
            assert len(c) == 12 and all(x["total"] == 100 for x in c.values()) and m["paired_ab_n"] == 100
            print(name, arm, split, m["paired_ab_swap_v6_strict"])
        passed.append(suite["per_candidate_verdicts"][arm]["passed_p57"])
    for bits in ("bf16", "l23q8_restq4"):
        key = "arm1_unguarded_unseen_fa_5_11_17_23_" + bits
        assert u["arms"][key]["paired_ab_swap_v6_strict"]["total"] == 25
        passed.append(u["verdicts"][key]["unseen_ood_passed_v6_strict"])
    if (all(passed) and j["judge_accuracy_overall"] >= 247/500 and j["judge_accuracy_abs_only"] >= 9/30
            and j["false_abstention_rate"] <= 0.05 and g["passed"] >= 36
            and a["answer_token_f1"] >= 0.315 and a["exact_symbol_f1"] >= 0.3293):
        eligible.append(name)
if not eligible:
    raise SystemExit("No checkpoint passed all gates")
print("Eligible after HP500 review and verified backup", eligible)
PY
```

## Preserve the run

Keep the worker original plus two independent durable copies, one off-host. Copy each checkpoint as it closes. Include adapter weights, configs, tokenizer, fingerprints, training summaries, logs, prediction and judge traces, reports, code revision, environment versions, exact commands, recipe and input hashes. Keep audited data and model snapshots in approved storage. Generate a relative SHA-256 manifest on the source, verify every file at both destinations and test restoring the selected adapter before promotion or worker teardown. Preserve failed runs for comparison. Keep raw paths and private records out of the public registry.

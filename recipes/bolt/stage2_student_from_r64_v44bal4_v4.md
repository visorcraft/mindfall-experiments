# stage2_student_from_r64_v44bal4_v4

**Candidate only.** The pinned parser and offline CPU replay passed. Quality, stability and promotion require a new GPU run. See [the paired audit](s2v3_forensics.md) for the measurements behind these choices.

## Training decision

Use a fresh student and freeze stage1_r64_text_teacher_v44bal4_v3/adapter_final (step 180, Wu25 268/500, zero invalid, SHA-256 `2dbafacbd3918a17261fbc3d12de2409e7174eebaea85584ef4fdfdd0a33d013`). V3 already used these weights. Changing the pin alone cannot recover its losses.

* Restore rank 32/alpha 64 and uniform peak 5e-5 across language attention and MLP. V3 had about one tenth the direct MLP update norm. Restore five text slots to practice full-context reading with the shared student. Keep 150 updates for a matched direct comparison. Extending to 180 would change cosine decay and expose 480 additional rows without evidence that the stronger optimizer needs them.
* Keep clean-support KL at 0.05, half v3's coefficient. This is a conservative test of extra teacher guidance on top of the direct learning rate. It retains the teacher-better mask, excludes EOS targets and leaves noisy-pack CE responsible for synthesis and stopping. No full-doc KL, P10b or Brier. The 407 temporal and multi-session draws carry 12,096 target words. Inspect arithmetic completion and latest-value selection alongside length.
* The 0.0225 cap gives 51 missing examples, halfway between 34 and 69 to within one example. Keep refusal UL 0.15 at 0.75 and citation EOS UL 0.35 at the original locations. More missing labels could exceed the FA budget. The cap is a training bound and cannot predict evaluation FA.
* Restore plain base KL 0.18 alongside empty base KL 0.25. Both sample at 0.35. Direct reached only 35/40. Check every checkpoint for drift. Keep symbol weighting and monitor formal vs git and SWE together. Preserve cf428 despite fewer distinct conditions than direct. Inspect both gated Suite 1 arms.
* The first success above both direct scores is 237. Promotion requires 247 and every companion gate. Compare temporal, multi and preference paired wins, correct missing decisions, FA and short-body counts against both baselines. Do not tune decoding, force minimum length, or use evaluation records for training. Retain the canonical Locked citation validator only for benchmark parity. Report raw results too.

## Preflight

Run the Bash blocks in order in a single shell with ROOT exported to a prepared worker tree. Use the exact trainer revision and a fresh destination. The preflight checks evaluation assets too. The CPU replay used only the training inputs and saved tokenizer.

```bash
set -euo pipefail
: "${ROOT:?Set ROOT to the worker root}"
T="$ROOT/mindfall/train"
D="$ROOT/data"
V="$D/v44_balanced_v4"
B="$ROOT/models/bolt_e4b_bf16"
R="$ROOT/ckpts/p2_retriever"
L="$D/longmemeval_s_cleaned.json"
OUT="$ROOT/runs/stage2_student_from_r64_v44bal4_v4"
U="$ROOT/code_s21/eval_unseen_ood_templates.py"
PAIRS="$OUT/cf428.jsonl"
TEACHER="$ROOT/runs/stage1_r64_text_teacher_v44bal4_v3/adapter_final"
TEACHER_WEIGHTS_SHA256="2dbafacbd3918a17261fbc3d12de2409e7174eebaea85584ef4fdfdd0a33d013"
unset PYTHONOPTIMIZE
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

## Construct the training-only pairs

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
  --text-rag-mix-ratio 0.3125 --require-document-memory --max-abstain-frac 0.0225 \
  --quantize-kv-prob 1.0 --quantize-kv-layer-bits 23:8,5:4,11:4,17:4 \
  --max-doc-tokens 2048 --max-qa-tokens 1024 --use-eval-packer \
  --doc-pack-order u_shape --doc-pack-order-prob 0.9 --u-shape-pad-distractors-to 8 \
  --u-shape-pad-prob 0.85 --u-shape-pad-gold-rank0-prob 0.85 \
  --lora-r 32 --lora-alpha 64 --lora-dropout 0.05 \
  --teacher-adapter "$TEACHER" --privileged-clean-support-kl-weight 0.05 \
  --max-steps 150 --save-steps 30 --grad-accum-steps 16 --fill-grad-accum \
  --lr 5e-5 --warmup-ratio 0.05 --weight-decay 0.01 --grad-clip 1.0 --global-attn-lr-mult 1 --l23-kv-lr-scale 1 \
  --plain-anchor-weight 0.18 --plain-anchor-prob 0.35 --plain-anchor-teacher base \
  --empty-anchor-weight 0.25 --empty-anchor-base-teacher --anchor-prob 0.35 \
  --symbol-loss-weight 3.5 --anti-bare-cite-eos-weight 0.35 --anti-bare-cite-cf-prob 0.30 \
  --anti-refusal-weight 0.15 --anti-refusal-prob 0.75 --anti-refusal-include-access-phrases \
  --teacher-kl-weight 0 --p10b-distill-logit-weight 0 --p10b-distill-attn-weight 0 \
  --w20-abstention-brier-weight 0 --output-dir "$OUT" 2>&1 | tee "$OUT/train.log"
```

## CPU replay

The real build_arg_parser accepted the complete command with allow_abbrev=False. Python 3.12.13, Transformers 5.27.1 and tokenizers 0.23.3 loaded the pinned final Bolt tokenizer locally. The trainer file matched the revision byte for byte. Replay used the real builder, joint cap, window tracker, safe packing, padding, U-shape, chat encoding, length checks, clean-support construction and forbidden-target resolution. Seed 216 gives cap seed 409, shared augmentation seed 233 and separate padding seed 216 XOR 0x19B10B5E. Text slots are 3, 6, 9, 12 and 16. Every KV slot uses the explicit profile.

The pool mixes 8,509 SFT draws and 1,106 resampled CF draws from 856 paired rows. The cap removes 126 of 339 missing targets from 9,615, leaving 213 of 9,489. A further 12 running-cap skips leave 51/2,400 (ceiling 54). No packing or length skips occurred. A control replay matched v3's final source mix, 34 abstentions, seven skips, 1,140 pads, 1,714 reorders, 1,465 clean candidates and auxiliary counts.

All tables are cumulative. Counts assume finite updates, no discarded windows and 48 cached plain prompts. Clean eligibility precedes the logit-dependent mask. Eight chunks is the successful padding result. Protected sources and unsuccessful draws can remain shorter.

| step | sampled | cap_skips | kept | kv | text | abs | abs_kv | git | swe | symbol | code | padded | reorder |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 30 | 483 | 3 | 480 | 330 | 150 | 8 | 5 | 22 | 31 | 32 | 85 | 224 | 336 |
| 60 | 967 | 7 | 960 | 660 | 300 | 21 | 13 | 50 | 53 | 50 | 153 | 450 | 687 |
| 90 | 1451 | 11 | 1440 | 990 | 450 | 30 | 21 | 69 | 86 | 84 | 239 | 693 | 1045 |
| 120 | 1931 | 11 | 1920 | 1320 | 600 | 41 | 29 | 97 | 120 | 112 | 329 | 933 | 1393 |
| 150 | 2412 | 12 | 2400 | 1650 | 750 | 51 | 37 | 131 | 163 | 148 | 442 | 1164 | 1741 |


| step | ood | cf_ul | ul_kv | cf | current_a | override_b | complete_ab | both_kv | temporal | multi |
|---|---|---|---|---|---|---|---|---|---|---|
| 30 | 24 | 24 | 17 | 65 | 40 | 25 | 2 | 0 | 46 | 45 |
| 60 | 57 | 57 | 42 | 118 | 63 | 55 | 8 | 4 | 94 | 82 |
| 90 | 89 | 89 | 65 | 164 | 84 | 80 | 13 | 6 | 140 | 112 |
| 120 | 120 | 120 | 85 | 215 | 112 | 103 | 15 | 7 | 174 | 153 |
| 150 | 143 | 143 | 101 | 271 | 132 | 139 | 29 | 15 | 220 | 187 |


| step | eligible | refusal | plain | empty | bare | cf_draw | bare_cf |
|---|---|---|---|---|---|---|---|
| 30 | 263 | 357 | 155 | 138 | 360 | 34 | 28 |
| 60 | 523 | 705 | 333 | 284 | 711 | 69 | 52 |
| 90 | 790 | 1063 | 509 | 434 | 1074 | 103 | 74 |
| 120 | 1058 | 1430 | 678 | 582 | 1437 | 132 | 97 |
| 150 | 1321 | 1772 | 872 | 728 | 1801 | 172 | 126 |

Complete pairs count distinct scenario IDs seen on both sides. Both KV requires each side on KV. The CF loader omits forbidden values. All 143 UL rows come from OOD, with 101 on KV. Bare counts direct EOS applications, cf_draw counts synthetic draws and bare_cf counts usable synthetic prefixes. The summary combines 1,801 direct and 126 synthetic. The JSON includes every source per step.

## Post-training audit

Stop on any mismatch. Intermediate summaries expose route totals and abstentions. Source and auxiliary totals are checked at the final step. Expect clean applications plus CE fallbacks to exhaust eligibility. The split depends on logits.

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
for step, abstain in [(30, 8), (60, 21), (90, 30), (120, 41), (150, 51)]:
    c = s if step == 150 else read(f"checkpoint-{step}/checkpoint_summary.json")
    assert c["steps" if step == 150 else "step"] == step
    assert c["kept_abstain"] == abstain and c["max_abstain_frac"] == 0.0225
    assert c["committed_route_counts"] == {"kv": 11*step, "text": 5*step}
    assert c["committed_kv_microbatches"] == 11*step and c["committed_text_rag_microbatches"] == 5*step
    assert c["text_rag_mix_ratio"] == 0.3125 and c["require_document_memory"]
    assert c["discarded_nonfinite_windows"] == c["discarded_incomplete_windows"] == 0
    assert c["scope"] == "fa_5_11_17_23" and c["layers"] == [5, 11, 17, 23]
    assert c["quantize_kv_effective"] and c["quantize_kv_prob"] == 1
    assert c["quantize_kv_layer_bits"] == "23:8,5:4,11:4,17:4"
    assert c["quantize_kv_bit_counts"] == {"mixed_explicit": 11*step}
    assert all(math.isfinite(c[k]) for k in ("mean_kv_loss", "mean_text_rag_loss", "final_loss" if step == 150 else "loss"))
    import hashlib
    folder = out / ("adapter_final" if step == 150 else f"checkpoint-{step}")
    for name,key in (("adapter_model.safetensors","weights_sha256"), ("adapter_config.json","config_sha256")):
        assert hashlib.sha256((folder/name).read_bytes()).hexdigest() == c[key]
    assert c["base_vo_fingerprint"]["vo_basis_sha256"] == "48014588a71e62d230d75a1c348d3d2c6a950a74599569ef61ef48b4da70ba99"
    assert {k: sorted(v.values()) for k, v in c["data_file_sha256"].items()} == expected_hashes
assert Path(s["teacher_adapter"]).resolve() == Path(os.environ["TEACHER"]).resolve()
assert s["teacher_adapter_weights_sha256"] == '2dbafacbd3918a17261fbc3d12de2409e7174eebaea85584ef4fdfdd0a33d013'
assert s["teacher_adapter_config_sha256"] == "29a2d59e732f0479fe478306233fc5a1bc115c6d257e22677e21d4cc698fd1f9"
assert Path(s["teacher_adapter"]).name == "adapter_final"
assert [s[k] for k in ("lora_r","lora_alpha","lr","global_attn_lr_mult","l23_kv_lr_scale")] == [32,64,5e-5,1,1]
assert s["grad_accum_steps"] == 16 and s["fill_grad_accum"] and s["max_steps"] == 150
assert s["teacher_kl_weight"] == s["same_path_rag_kl_weight"] == s["p10b_distill_logit_weight"] == 0
assert s["p10b_distill_attn_weight"] == s["p10b_distill_applied"] == s["w20_abstention_brier_weight"] == 0
assert s["privileged_clean_support_kl_weight"] == 0.05
assert 0 < s["privileged_clean_support_kl_applied"] <= 1321
assert s["privileged_clean_support_kl_applied"] + s["privileged_clean_support_kl_ce_fallback"] == 1321
assert s["mem_off_max_abs_diff"] == 0 and s["long_context_equiv_d_len"] > 512
assert 0.995 <= s["long_context_equiv_cos"] <= 1.000001
assert [s[k] for k in ("pre_cap_total","pre_cap_abstain","dropped_abstain","post_cap_total","post_cap_abstain")] == [9615,339,126,9489,213]
assert s["total_sampled"] == 2412 and s["total_kept"] == 2400 and s["kept_abstain"] == 51
assert s["skip_reasons"] == {"abstain_cap_exceeded":12}
assert s["effective_cf_ratio"] == round(271/2400,6) and s["effective_abstain_ratio"] == round(51/2400,6)
assert s["kept_by_source"] == {'cf:current_a': 132,
 'cf:override_b': 139,
 'git_evolution': 131,
 'multidoc_conflict_latest': 46,
 'multidoc_override_distractor': 38,
 'multidoc_temporal_session': 31,
 'personal_aggregate': 143,
 'personal_duration': 156,
 'personal_missing': 10,
 'personal_preference': 154,
 'personal_sum': 160,
 'personal_update': 153,
 'personamem_dev': 13,
 'step2_ood_prior_override': 143,
 'swe_resolution': 163,
 'v4_exact_symbol_copy': 148,
 'w21_knowledge_update': 62,
 'w21_multisession_agg': 187,
 'w21_nearmiss_abs_twin': 41,
 'w21_nearmiss_pos_twin': 78,
 'w21_personal_preference': 52,
 'w21_temporal_reasoning': 220}
assert s["extra_sft_rows_used"] == 480 and s["symbol_loss_weight"] == 3.5
assert s["cf_unlikelihood_applied"] == 143 and s["cf_unlikelihood_weight"] == 0.10
assert s["use_eval_packer"] and s["doc_pack_order"] == "u_shape" and s["doc_pack_order_prob"] == 0.9
assert s["u_shape_pad_prob"] == s["u_shape_pad_gold_rank0_prob"] == 0.85
assert s["u_shape_pad_distractors_to"] == s["mean_u_shape_padded_chunks"] == 8
assert s["u_shape_padded_applied"] == 1164 and s["doc_pack_order_applied"] == 1741
assert s["anti_bare_cite_eos_weight"] == 0.35 and s["anti_bare_cite_cf_prob"] == 0.30
assert s["anti_bare_cite_applied"] == 1927 and s["anti_bare_cite_cf_applied"] == 126
assert s["anti_refusal_include_access_phrases"] and s["anti_refusal_weight"] == 0.15
assert s["anti_refusal_prob"] == 0.75 and s["anti_refusal_applied"] == 1772
assert s["plain_anchor_cache_size"] == 48 and s["plain_anchor_teacher"] == "base" and s["empty_anchor_base_teacher"]
assert s["plain_anchor_weight"] == 0.18 and s["empty_anchor_weight"] == 0.25
assert s["plain_anchor_prob"] == s["anchor_prob"] == 0.35
assert s["plain_anchor_applied"] == 872 and s["empty_anchor_applied"] == 728
assert all(math.isfinite(s[k]) for k in ("mean_privileged_clean_support_kl","mean_plain_anchor_kl","mean_empty_anchor_kl"))
print("Stage 2 v4 training audit passed")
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

Require all 12 conditions on both Suite 1 splits. Check the built-in P5.7 verdict for each standalone arm, including current and override ≥0.90, strict paired swap ≥0.85 same and ≥0.90 OOD, memory-off equivalence, boundary leaks and both defense-in-depth checks. Inspect per-condition leaks. Require both strict Unseen verdicts. Reject partial or invalid runs and rerun affected evaluations in fresh directories.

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
            passed.append(m["paired_ab_swap_v6_strict"] >= (0.90 if split == "ood_format" else 0.85))
            passed.append(min(c[k]["rate"] for k in ("current_a","override_b")) >= 0.90)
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

# Bolt E4B Stage-2 MongrelKV student from the v44 balanced v3 teacher

Train a fresh rank-16 student on unrotated `nvidia/NVIDIA-Nemotron-3.5-Bolt-E4B-BF16`. Load the [Stage-1 rank-64 adapter](stage1_r64_text_teacher_v44bal3.md) as a frozen teacher only. Keep the student independent of the teacher at inference. The [machine recipe](stage2_student_from_r64_v44bal3.json) covers the same commands. CPU replay and CLI parsing are complete. Student GPU results are pending.

## Teacher selection

All teacher evaluations used `prompt_text_rag` with 500 valid judgments and zero invalid.

| Teacher | Overall | non_abs | _abs | FA | GenCap |
| --- | --- | --- | --- | --- | --- |
| checkpoint-45 | 225/500 (45.0%) | 43.19% | 22/30 (73.3%) | 18.72% | 36/40 |
| **checkpoint-90** | **238/500 (47.6%)** | **46.60%** | **19/30 (63.3%)** | **8.94%** | **36/40 (9/9/9/9)** |
| checkpoint-135 | 234/500 (46.8%) | 44.89% | 23/30 (76.7%) | 17.66% | 36/40 |
| adapter_final (180) | 240/500 (48.0%) | 46.17% | 23/30 (76.7%) | 14.89% | 37/40 |

Use checkpoint-90 for the highest non_abs and lowest false abstention rate. For a separate run prioritizing overall accuracy and GenCap, use adapter_final with weights SHA-256 `02e8d14b2ae1fbc881d1a591b27e3ef87cdb1abf0272753149b3e082d97ddf7f`. Change the teacher path, both weights checks and output directory together. Its 14.89% FA increases the risk of teaching false refusals.

Keep teacher and data matched. The old v43 teacher on v44 balanced v3 (Colab v44bal3_s150) scored 198/500, 26 fewer correct than matched Modal FA4_R16 at 224/500. Use the audited main file, conflict v2 twice, and the exact Stage-2 OOD supplement below.

## Training decisions

* Modal FA4_R16 (four layers, 12 KV and four text, rank 16) scored 224/500 versus FA5_R32 (five layers, 8/8, rank 32) at 201/500. Reuse the winning combination. Those 23 questions cannot isolate rank or establish optimal learning rates. Use alpha 32 and peak rates of 5e-6 for ordinary parameters, 5e-5 for global attention and 1.25e-5 for L23 K/V after the 0.25 fan-out scaling. Saving every 30 updates captures 60, 90 and 120 before the final 150 and aligns with the direct student.
* Keep both retention anchors on the frozen base. Raising plain-anchor weight from 0.10 to 0.25 in the b_kv150 pa025 ablation cost ten correct answers (227 to 217) with GenCap unchanged at 35/40.
* Refusal rows appeared roughly 3 to 4 times as potent on v44 balanced v3 as on v43. At 3.5 to 4.6% dosage, the student runs reached 63 to 77% _abs and 12 to 18% FA. Direct r32 step 90 scored 226/500 with 62 false abstentions (13.19%). Cap at 2% and apply refusal-prefix unlikelihood on answerable document rows with weight 0.15 and probability 0.50.
* Use `--privileged-clean-support-kl-weight 0.10` as a conservative starting weight. On answerable KV rows with required IDs and usable support, the teacher sees only required blocks. The student sees the noisy pack. The trainer excludes recognized leading citations and EOS targets, falls back to CE for unsafe rows (teacher NLL above 3 or more than 1 above student NLL), and masks tokens where teacher NLL exceeds student NLL at default tolerance zero. These checks reduce risk but cannot detect every false refusal.
* Leave full-document KL off. `--w20-teacher-kl-skip-abstain` only skips labeled refusals and has no effect here. Omit same-path KL and P10b logit and attention distillation. `--p10b-distill-attn-weight` matches biased KV attention maps and its route gate admits refusal rows. Leave `--w20-abstention-brier-weight` off too. It trains a label-based KV refusal probability on abstentions and selected hard positives by default, adding another refusal signal.

## Preflight

Run the Bash blocks in order in one shell. Export `ROOT` as the worker root with Mindfall at `$ROOT/mindfall` (revision `70fc3fb090145755c9c881dc0f1d63a71aac046c`), the original model in `models/bolt_e4b_bf16`, W21's dense retriever in `ckpts/p2_retriever` and the data tree below. Activate the Mindfall CUDA BF16 environment with PEFT and Gemma 4 support. Make the HF judge available locally or through the HF cache.

Stage the pinned S21 Unseen OOD script separately under `code_s21`. It is absent from the pinned Mindfall tree. Use the two hashed Suite 1 diagnostic checkpoints below. The first four data hashes cover training inputs. The remaining files are for evaluation and overlap checks. Hash stored bytes before decompression.

```bash
set -euo pipefail
: "${ROOT:?Set ROOT to the worker root}"
T="$ROOT/mindfall/train"
D="$ROOT/data"
V="$D/v44_balanced_v3"
B="$ROOT/models/bolt_e4b_bf16"
R="$ROOT/ckpts/p2_retriever"
L="$D/longmemeval_s_cleaned.json"
OUT="$ROOT/runs/stage2_student_from_r64_v44bal3"
OOD="$OUT/ood96.jsonl"
U="$ROOT/code_s21/eval_unseen_ood_templates.py"
TEACHER="$ROOT/runs/stage1_r64_text_teacher_v44bal3/checkpoint-90"
PAIRS="$OUT/cf428.jsonl"
test "$(git -C "$ROOT/mindfall" rev-parse HEAD)" = "70fc3fb090145755c9c881dc0f1d63a71aac046c"
(cd "$TEACHER" && sha256sum --check - <<'SHA'
9e3c1dc90bf4b9b55c8edcb8fbabea690a3940235513de91c4b3e4391d8fb0e3  adapter_model.safetensors
9e4bdd64a996ae2c648687d544b7fc36c6445c4711cb32e1e71233c357b3d178  adapter_config.json
cc8d3a0ce36466ccc1278bf987df5f71db1719b9ca6b4118264f45cb627bfe0f  tokenizer.json
SHA
)
test -f "$B/config.json" && test -d "$R" || exit 1
(cd "$D" && sha256sum --check - <<'SHA'
376c0f33047412db1a3d0594cec52c76ce21d42b361493ef9413d70722756626  v44_balanced_v3/p4_approach1_sft_v44_balanced_v3_docs_train.jsonl.gz
1df78ad39bec9a91b44852113d6bb801c292f16cedf797659cb977fe5d048e8e  v44_balanced_v3/multidoc_conflict_sft_v2.jsonl
2dcab8ff90b19d060cbff59c5efbd49c08da454e21a8f83ffda2839d2995ced5  v5_data/v5_cf_docs_train.jsonl
89b7d962e6895dd16b6d13f55a83cc9227b6b97f5105c347face22b4b239c76f  v5_data/v5_cf_bank.jsonl.gz
d6f21ea9d60a0d56f34a05b609c79c88a451d2ae03597821ea3d5a9678c3a442  longmemeval_s_cleaned.json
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
SHA
)
python "$U" --mindfall-dir "$ROOT/mindfall" --self-test
mkdir -p "$ROOT/runs"
mkdir "$OUT"
```

## Prepare paired counterfactuals and raw QA

Select 428 training scenarios by SHA-256 of scenario ID, retaining current_a and override_b in source order. This gives the loader exactly its 856-row budget. The trainer shuffles individual rows, so only some pairs reach both sides in 150 steps. Other v5 conditions remain in evaluation.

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

The audited 6,012 rows include 2,698 W21 examples. Only 299 answerable and 299 refusal rows carry the near-miss twin labels. The other 2,100 W21 rows cover aggregation, temporal reasoning, preference and updates. The main file also includes 3,040 personal rows and cleaned archival, SWE and git data. It has 359 hard abstentions, 72.02% multi-cite and zero reported CC-BY-SA, PII or evaluation overlap. The 240 conflict v2 rows have zero stale answers or ties. Do not inject a separate W21 stream.

The 4,800 v5 train rows use `same_dist`. The bank varies four standard templates across config, API, policy and prior examples. There is no trainer flag for OOD template augmentation. The CF loader validates train eligibility and joins bank documents, then drops forbidden values and emits chat rows. **CF unlikelihood would fire zero times on those rows.**

Generate a small separate input with the pinned Step 2 builder. It rotates four standard templates, changes value ranges and identifiers and supplies 48 override/alternative pairs with literal targets. Keep Unseen templates held out. Use the evaluation files only for exclusion hashes. Run this block before using the JSON argument arrays too.

```bash
PYTHONPATH="$T" python - "$OOD" "$D/locked_120_chat.jsonl" "$D/locked_120_rust_tiered_v1.jsonl" \
  "$D/v5_data/v5_cf_eval_same_dist.jsonl" "$D/v5_data/v5_cf_eval_ood_format.jsonl" \
  "$D/hotpotqa_500.jsonl" "$L" <<'PY'
import json, sys
from pathlib import Path
import build_step2_reading_distill_sft as b
q, p, n = b.load_eval_leakage_hashes(list(map(Path, sys.argv[2:])))
rows, stats = b.build_step2_ood_prior_override_rows(n_rows=96, seed=53, eval_q_hashes=q, eval_p_hashes=p)
assert len(rows) == 96 and stats["twin_pairs"] == 48
b.verify_zero_eval_leakage(rows, q, p)
with open(sys.argv[1], "x", encoding="utf-8") as f:
    for row in rows:
        print(json.dumps(row, sort_keys=True), file=f)
PY
(cd "$OUT" && sha256sum --check - <<'SHA'
0f3b84036471b3844fff3fb8bdb651b1ff29de676fcf3b50d3c7a9faf3655ca9  ood96.jsonl
SHA
)
```

## Train Bolt

Use one process on one GPU. AdamW uses eight warmup steps and cosine decay toward 10% of peak. The scope selects KV layers. LoRA covers language attention and MLP projections. Quantize layer 23 at eight bits and 5, 11 and 17 at four bits on every KV example.

```bash
python -u "$T/train_approach2_mongrel_kv_lora.py" \
  --model "$B" --scope fa_5_11_17_23 --bf16 --seed 216 \
  --train-data "$V/p4_approach1_sft_v44_balanced_v3_docs_train.jsonl.gz" "$OOD" \
  --extra-sft-jsonl "$V/multidoc_conflict_sft_v2.jsonl" --extra-sft-upsample 2 \
  --cf-train-data "$PAIRS" \
  --cf-bank-data "$D/v5_data/v5_cf_bank.jsonl.gz" --cf-mix-ratio 0.115 --cf-unlikelihood-weight 0.10 \
  --text-rag-mix-ratio 0.25 --require-document-memory --max-abstain-frac 0.020 \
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
  --anti-refusal-weight 0.15 --anti-refusal-prob 0.50 --output-dir "$OUT" 2>&1 | tee "$OUT/train.log"
```

## CPU replay and acceptance

With the checkpoint-90 tokenizer, seed 216 and cap seed 409, mix 6,012 main + 480 conflict + 96 raw QA = 6,588 SFT with 856 CF. The pool cap removes 215 of 359 abstentions from 7,444 rows, leaving 144 in 7,229. The running cap skips five more draws. No packing or length skips occurred. Text occupies slots 4, 8, 12 and 16. Final refusal dosage is 38/2,400 (1.58%, target 35 to 50, ceiling 48).

Cumulative counts assume finite windows and a 48-entry plain-anchor cache. Count A/B pairs by scenario ID. UL counts require resolved forbidden token targets. Clean-support candidates precede model-dependent KL masking and CE fallback.

| step | draws | kv | text | abstain | abstain_kv | cf | current_a | override_b | complete_ab | both_kv | ul_eligible | ul_kv | clean_support_candidates |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 30 | 485 | 360 | 120 | 8 | 6 | 55 | 28 | 27 | 4 | 3 | 5 | 4 | 310 |
| 60 | 965 | 720 | 240 | 14 | 11 | 113 | 61 | 52 | 8 | 6 | 15 | 11 | 615 |
| 90 | 1445 | 1080 | 360 | 21 | 16 | 170 | 91 | 79 | 16 | 10 | 22 | 18 | 914 |
| 120 | 1925 | 1440 | 480 | 29 | 21 | 218 | 116 | 102 | 31 | 15 | 30 | 24 | 1233 |
| 150 | 2405 | 1800 | 600 | 38 | 27 | 271 | 136 | 135 | 46 | 22 | 32 | 26 | 1539 |

Check these summaries before evaluation. Step 150 is saved only as `adapter_final`. Investigate any drift, including missing teacher activity.

```bash
python - "$OUT" <<'PY'
import json, math, sys
from pathlib import Path
out = Path(sys.argv[1])
for step, expected in [(30, 8), (60, 14), (90, 21), (120, 29)]:
    c = json.loads((out / f"checkpoint-{step}/checkpoint_summary.json").read_text())
    assert c["step"] == step and c["kept_abstain"] == expected
    assert c["committed_kv_microbatches"] == 12 * step and c["committed_text_rag_microbatches"] == 4 * step
s = json.loads((out / "train_summary.json").read_text())
assert s["steps"] == 150 and s["total_sampled"] == 2405 and s["total_kept"] == 2400
assert s["committed_kv_microbatches"] == 1800 and s["committed_text_rag_microbatches"] == 600
assert s["quantize_kv_bit_counts"] == {"mixed_explicit": 1800}
assert s["discarded_nonfinite_windows"] == s["discarded_incomplete_windows"] == 0
assert s["teacher_adapter_weights_sha256"] == "9e3c1dc90bf4b9b55c8edcb8fbabea690a3940235513de91c4b3e4391d8fb0e3"
assert s["teacher_adapter_config_sha256"] == "9e4bdd64a996ae2c648687d544b7fc36c6445c4711cb32e1e71233c357b3d178"
assert s["teacher_kl_weight"] == s["p10b_distill_logit_weight"] == s["p10b_distill_attn_weight"] == s["w20_abstention_brier_weight"] == 0
assert s["privileged_clean_support_kl_weight"] == 0.10
assert 0 < s["privileged_clean_support_kl_applied"] <= 1539
assert s["base_vo_fingerprint"]["vo_basis_sha256"] == "48014588a71e62d230d75a1c348d3d2c6a950a74599569ef61ef48b4da70ba99"
assert [s[k] for k in ("pre_cap_total", "pre_cap_abstain", "post_cap_total", "post_cap_abstain")] == [7444, 359, 7229, 144]
assert s["skip_reasons"] == {"abstain_cap_exceeded": 5} and s["kept_abstain"] == 38
k = s["kept_by_source"]
assert k["cf:current_a"] == 136 and k["cf:override_b"] == 135
assert k["w21_nearmiss_pos_twin"] == 100 and k["w21_nearmiss_abs_twin"] == 32
assert k["step2_ood_prior_override"] == s["cf_unlikelihood_applied"] == 32
assert s["plain_anchor_cache_size"] == 48 and s["plain_anchor_teacher"] == "base" and s["empty_anchor_base_teacher"]
assert min(s["plain_anchor_applied"], s["empty_anchor_applied"], s["anti_refusal_applied"]) > 0
assert all(math.isfinite(s[x]) for x in ("final_loss", "mean_privileged_clean_support_kl", "mean_plain_anchor_kl", "mean_empty_anchor_kl"))
PY
```

## Evaluate every saved adapter

Start with step 150, then 120 and 90. Run 60 and 30 for comparison. Use the shipped KV arm for full LongMemEval-S and the official Wu et al. (ICLR 2025) HF judge. Keep fresh directories for every evaluation.

Suite 1 defaults select just four conditions present in these manifests. The inline launcher expands the condition list for this process only. CPU selection verified 100 matched scenarios × 12 conditions per split. Use the compatibility override only with the hashed legacy untagged pocket and reader above. Report arm1 unguarded separately. Arms 2 and 3 are front-gated standalone KV (BF16 and INT8), and arm4 adds the literal channel. The Suite 1 runner has no mixed-bit arm. Unseen OOD tests unguarded BF16 and shipped mixed bits.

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

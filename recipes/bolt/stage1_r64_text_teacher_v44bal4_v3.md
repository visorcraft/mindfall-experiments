# Stage-1 plain-text RAG teacher v3 on v44 balanced v4 + ood288

Train a fresh rank-64 LoRA on saved ground-truth answers. Use the original unrotated `nvidia/NVIDIA-Nemotron-3.5-Bolt-E4B-BF16` base. Omit both `--teacher-adapter` and `--init-adapter`. All main examples use text RAG. The frozen base supplies only auxiliary retention targets. See the [machine recipe](stage1_r64_text_teacher_v44bal4_v3.json).

## Preflight

Run the Bash blocks in order in one shell. Export `ROOT` as the worker root with Mindfall at `$ROOT/mindfall` (revision `70fc3fb090145755c9c881dc0f1d63a71aac046c`), the original model in `models/bolt_e4b_bf16`, W21's dense retriever in `ckpts/p2_retriever` and the data tree below. Activate the Mindfall CUDA BF16 environment with PEFT and Gemma 4 support. Make the HF judge available locally or through the HF cache.

This revision changes only the training inputs and run directory from v2. The v4 manifest reports 7,453 main rows including 339 abstentions, 531 Git rows, 608 SWE rows and 540 exact-symbol rows. It marks the dataset commercial-clean and reports zero duplicate question-document-answer triples, eight-gram matches, PII pattern hits or prohibited marker hits. The 240 conflict rows are unchanged. Hash the stored bytes before decompression. The sixth file is evaluation only.

`ood288.jsonl` adds 288 twin pairs (576 rows) to base SFT, separate from the 5% CF mix. Each `step2_ood_prior_override` row uses `raw_qa_format`. The trainer checks the raw document length and uses `build_paired_token_ids`, bypassing chat formatting, distractor padding and reordering. Under `--text-rag-only` the document and question are text context for supervised answer prediction. The CF unlikelihood gate can apply on this route to answerable raw QA rows with documents and forbidden values. As in v2, omitting `--cf-unlikelihood-weight` leaves it at 0.0, so forbidden values incur no penalty.

```bash
set -euo pipefail
: "${ROOT:?Set ROOT to the worker root}"
T="$ROOT/mindfall/train"
D="$ROOT/data"
V="$D/v44_balanced_v4"
B="$ROOT/models/bolt_e4b_bf16"
R="$ROOT/ckpts/p2_retriever"
L="$D/longmemeval_s_cleaned.json"
OUT="$ROOT/runs/stage1_r64_text_teacher_v44bal4_v3"
test -f "$B/config.json" && test -d "$R" || exit 1
(cd "$D" && sha256sum --check - <<'SHA'
af971c0f1effac90e8ccb7dc20d655784ac1889e7a3a011e7ac27836b5af369c  v44_balanced_v4/p4_approach1_sft_v44_balanced_v4_docs_train.jsonl.gz
93602fa8d581d29189d74442e04f249304f5773fdcf3fccfb7dd467bf4c32605  v44_balanced_v4/ood288.jsonl
1df78ad39bec9a91b44852113d6bb801c292f16cedf797659cb977fe5d048e8e  v44_balanced_v4/multidoc_conflict_sft_v2.jsonl
2dcab8ff90b19d060cbff59c5efbd49c08da454e21a8f83ffda2839d2995ced5  v5_data/v5_cf_docs_train.jsonl
89b7d962e6895dd16b6d13f55a83cc9227b6b97f5105c347face22b4b239c76f  v5_data/v5_cf_bank.jsonl.gz
d6f21ea9d60a0d56f34a05b609c79c88a451d2ae03597821ea3d5a9678c3a442  longmemeval_s_cleaned.json
SHA
)
mkdir -p "$ROOT/runs"
mkdir "$OUT"
```

## Train Bolt

AdamW uses the built-in cosine decay toward 10% of peak after nine warmup steps. Use one GPU and one process. Keep the full pool for shuffling and cap enforcement. The 2,880-example limit comes from successful updates.

```bash
python -u "$T/train_approach2_mongrel_kv_lora.py" \
  --model "$B" --scope fa_5_11_17_23 --bf16 --seed 53 --text-rag-only \
  --train-data "$V/p4_approach1_sft_v44_balanced_v4_docs_train.jsonl.gz" "$V/ood288.jsonl" \
  --extra-sft-jsonl "$V/multidoc_conflict_sft_v2.jsonl" --extra-sft-upsample 2 \
  --cf-train-data "$D/v5_data/v5_cf_docs_train.jsonl" \
  --cf-bank-data "$D/v5_data/v5_cf_bank.jsonl.gz" --cf-mix-ratio 0.05 \
  --max-doc-tokens 2048 --max-qa-tokens 1024 --use-eval-packer --doc-pack-order u_shape \
  --doc-pack-order-prob 0.9 --u-shape-pad-distractors-to 8 \
  --u-shape-pad-prob 0.85 --u-shape-pad-gold-rank0-prob 0.85 \
  --lora-r 64 --lora-alpha 128 --lora-dropout 0.05 --teacher-kl-weight 0 \
  --max-steps 180 --grad-accum-steps 16 --fill-grad-accum --save-steps 45 \
  --lr 5e-5 --global-attn-lr-mult 1 --warmup-ratio 0.05 --weight-decay 0.01 --grad-clip 1.0 \
  --symbol-loss-weight 3.5 --max-abstain-frac 0.015 \
  --anti-refusal-weight 0.25 --anti-refusal-prob 0.65 \
  --plain-anchor-weight 0.35 --plain-anchor-prob 0.45 --plain-anchor-teacher base \
  --plain-anchor-max-new-tokens 48 --output-dir "$OUT" 2>&1 | tee "$OUT/train.log"
```

## Calibration and acceptance

W21 v2 r64 used a separate 37.5% near-miss quota. At 0.015, `cap_post_mix_abstain_pools` reduced 643/16,126 to 235/15,718. Base SFT had priority. Rebuilding the pools leaves zero refusals among 2,400 near-miss rows, yet that pool supplied 1,080 committed microbatches. Only the remaining 1,800 committed examples could contribute refusals. The cumulative runtime ceiling was 43. The summary records 19/2,880 (0.66%), 56 long questions, 9 unfit documents, 4 truncated answers and **zero** runtime cap skips. The ceiling never guaranteed a quota.

There is no separate near-miss stream. Seed 53 mixes 7,453 + 576 + 2 × 240 = 8,509 SFT rows with round(8,509 × 0.05 / 0.95) = 448 CF rows. With 8,618 positives, the pre-loop cap (seed 53 + 193) keeps floor(8,618 × 0.015 / 0.985) = 131 abstentions. Dropping 208 reduces 339/8,957 to 131/8,749. Before accepting an abstention, `StepWindowCommitTracker` checks that its inclusion keeps the cumulative fraction across committed and open windows at or below 0.015. Failed windows roll back. The final ceiling is 43.

CPU replay with W21's saved Bolt tokenizer, trainer packing and finite 16-row windows gave **30/2,880 abstentions (1.04%)** from 2,883 draws. The runtime cap skipped three rows. Packing and length checks skipped zero. The 559 code exposures comprise Git, SWE and exact-symbol rows. All counts below are cumulative. Padded rows reached eight chunks before ordering.

| Step | Kept | Abstentions | Git | SWE | Exact symbol | OOD | CF | Padded |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 45 | 720 | 6 | 40 | 52 | 36 | 58 | 36 | 328 |
| 90 | 1,440 | 13 | 92 | 99 | 87 | 102 | 69 | 716 |
| 135 | 2,160 | 22 | 145 | 146 | 134 | 148 | 95 | 1,091 |
| 180 | 2,880 | 30 | 194 | 189 | 176 | 191 | 134 | 1,445 |

Compare `kept_abstain` in each intermediate `checkpoint_summary.json` and the final `train_summary.json` against the table. Investigate any drift in hashes, tokenizer, `skip_reasons`, `kept_by_source`, `effective_cf_ratio` or discarded windows. The GPU summary determines actual exposure.

Use W21 r64's anti-refusal weight and probability of 0.25 and 0.65 on eligible answerable document rows. Use the frozen base for plain anchors with weight 0.35 and probability 0.45. Keep anchor generation at 48 tokens. GenCap itself uses 192.

```bash
python - "$OUT/train_summary.json" <<'PY'
import json, math, sys
s = json.load(open(sys.argv[1]))
assert s["steps"] == 180 and s["total_kept"] == s["committed_text_rag_microbatches"] == 2880
assert s["committed_kv_microbatches"] == s["discarded_nonfinite_windows"] == s["discarded_incomplete_windows"] == 0
assert [s[k] for k in ("pre_cap_total", "pre_cap_abstain", "post_cap_total", "post_cap_abstain")] == [8957, 339, 8749, 131]
assert s["base_vo_fingerprint"]["vo_basis_sha256"] == "48014588a71e62d230d75a1c348d3d2c6a950a74599569ef61ef48b4da70ba99"
assert s["plain_anchor_teacher"] == "base" and s["plain_anchor_cache_size"] == 48
assert s["anti_refusal_applied"] > 0 and s["plain_anchor_applied"] > 0
assert math.isfinite(s["mean_plain_anchor_kl"]) and math.isfinite(s["final_loss"])
print(s["kept_abstain"], s["effective_abstain_ratio"], s["skip_reasons"], s["effective_cf_ratio"])
assert s["kept_abstain"] == 30
assert s["cf_unlikelihood_weight"] == s["cf_unlikelihood_applied"] == 0
counts = s["kept_by_source"]
assert [counts[k] for k in ("git_evolution", "swe_resolution", "v4_exact_symbol_copy", "step2_ood_prior_override")] == [194, 189, 176, 191]
assert sum(v for k, v in counts.items() if k.startswith("cf:")) == 134
assert s["skip_reasons"] == {"abstain_cap_exceeded": 3}
assert s["u_shape_padded_applied"] == 1445 and s["mean_u_shape_padded_chunks"] == 8
PY
```

## Evaluate every saved adapter

Evaluate step 90 first, then step 45, `adapter_final` (step 180) and step 135. Generate the full unmodified LongMemEval-S set with W21 retrieval, then run the official Wu et al. (ICLR 2025) prompts with the local HF judge. Proxy scores cannot qualify a candidate. Use the same adapter for GenCap. Each evaluation gets an unused directory.

```bash
for CKPT in checkpoint-90 checkpoint-45 adapter_final checkpoint-135; do
  A="$OUT/$CKPT"
  E="$OUT/eval/$CKPT"
  mkdir -p "$OUT/eval"
  mkdir "$E"
  python "$T/eval_longmemeval_s.py" --model "$B" --adapter-path "$A" \
    --dataset-path "$L" --retriever-dir "$R" --arms prompt_text_rag \
    --scope fa_5_11_17_23 --pack-order u_shape --top-k 8 --max-doc-tokens 2048 \
    --max-new-tokens 128 --max-examples 0 --seed 42 --bf16 --output-dir "$E/lme"
  python "$T/eval_longmemeval_s.py" --dataset-path "$L" \
    --judge-predictions "$E/lme/longmemeval_s_traces.jsonl" --judge-backend hf \
    --judge-model Qwen/Qwen2.5-14B-Instruct --judge-arms prompt_text_rag \
    --judge-baseline-arm prompt_text_rag --bf16 --output-dir "$E/judge"
  python "$T/eval_general_capability.py" --model "$B" --adapter-path "$A" \
    --label "$CKPT" --max-new-tokens 192 --bf16 --out-dir "$E/gencap"
done
```

Require **500/500 valid, inv=0**, Wu25 ≥247/500, abs_only ≥9/30, FA ≤5.0% (at most 23/470) and GenCap ≥36/40 together on one checkpoint. Reject incomplete runs and invalid judgments. Resolve failures and rerun the affected evaluation in a fresh directory without dropping questions.

```bash
python - "$OUT/eval" "$L" <<'PY'
import json, sys
from pathlib import Path
ids = {x["question_id"] for x in json.load(open(sys.argv[2]))}
eligible = []
for name in ("checkpoint-90", "checkpoint-45", "adapter_final", "checkpoint-135"):
    e = Path(sys.argv[1]) / name
    cfg = json.loads((e / "lme/longmemeval_s_report.json").read_text())["run_config"]
    assert cfg["retriever_sha256"] == "a483def1e943f03202ca710a1ac1da7b5c855ad6bec539ef9bbf39978ee7203f"
    rows = [json.loads(line) for line in (e / "judge/longmemeval_judge_traces.jsonl").open()]
    assert len(rows) == len(ids) == 500 and {r["question_id"] for r in rows} == ids
    assert sum(r["is_abstention"] for r in rows) == 30
    j = json.loads((e / "judge/longmemeval_judge_report.json").read_text())["arms"]["prompt_text_rag"]
    g = json.loads((e / "gencap/general_capability_results.json").read_text())
    assert j["n"] == j["n_valid_judgments"] == 500 and j["judge_invalid_count"] == 0
    assert g["total"] == 40 and g["adapter_sha256"] == cfg["adapter_sha256"]
    if (j["judge_accuracy_overall"] >= 247/500 and j["judge_accuracy_abs_only"] >= 9/30
            and j["false_abstention_rate"] <= 0.05 and g["passed"] >= 36):
        eligible.append(name)
if not eligible:
    raise SystemExit("No checkpoint passed all gates")
print("Eligible after verified backup", eligible)
PY
```

## Preserve the run

Keep the worker original plus two independent durable copies, one off-host. Copy each checkpoint as it closes. Include adapter weights, configs, tokenizer, fingerprints, training summaries, logs, prediction and judge traces, reports, code revision, environment versions, exact commands, recipe and input hashes. Keep audited data and model snapshots in approved storage. Generate a relative SHA-256 manifest on the source, verify every file at both destinations and test restoring the selected adapter before promotion or worker teardown. Preserve failed runs for comparison. Keep raw paths and private records out of the public registry.

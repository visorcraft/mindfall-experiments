# Stage-1 plain-text RAG teacher on v44 balanced v3

Train a fresh rank-64 LoRA on saved ground-truth answers. Use the original unrotated `nvidia/NVIDIA-Nemotron-3.5-Bolt-E4B-BF16` base. Omit both `--teacher-adapter` and `--init-adapter`. All main examples use text RAG. The frozen base supplies only auxiliary retention targets. See the [machine recipe](stage1_r64_text_teacher_v44bal3.json).

## Preflight

Run the Bash blocks in order in one shell. Export `ROOT` as the worker root with Mindfall at `$ROOT/mindfall` (revision `70fc3fb090145755c9c881dc0f1d63a71aac046c`), the original model in `models/bolt_e4b_bf16`, W21's dense retriever in `ckpts/p2_retriever` and the data tree below. Activate the Mindfall CUDA BF16 environment with PEFT and Gemma 4 support. Make the HF judge available locally or through the HF cache.

The commercial-clean, codex-PASS main file has 6,012 rows, 72.02% multi-cite and 359 hard abstentions. The audit reports zero CC-BY-SA, PII or evaluation overlap. The 240 conflict rows have zero stale answers and zero ties. The last two training hashes match Run B and W21. Hash the stored bytes before decompression. The fifth file is evaluation only.

```bash
set -euo pipefail
: "${ROOT:?Set ROOT to the worker root}"
T="$ROOT/mindfall/train"
D="$ROOT/data"
V="$D/v44_balanced_v3"
B="$ROOT/models/bolt_e4b_bf16"
R="$ROOT/ckpts/p2_retriever"
L="$D/longmemeval_s_cleaned.json"
OUT="$ROOT/runs/stage1_r64_text_teacher_v44bal3"
test -f "$B/config.json" && test -d "$R" || exit 1
(cd "$D" && sha256sum --check - <<'SHA'
376c0f33047412db1a3d0594cec52c76ce21d42b361493ef9413d70722756626  v44_balanced_v3/p4_approach1_sft_v44_balanced_v3_docs_train.jsonl.gz
1df78ad39bec9a91b44852113d6bb801c292f16cedf797659cb977fe5d048e8e  v44_balanced_v3/multidoc_conflict_sft_v2.jsonl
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
  --train-data "$V/p4_approach1_sft_v44_balanced_v3_docs_train.jsonl.gz" \
  --extra-sft-jsonl "$V/multidoc_conflict_sft_v2.jsonl" --extra-sft-upsample 2 \
  --cf-train-data "$D/v5_data/v5_cf_docs_train.jsonl" \
  --cf-bank-data "$D/v5_data/v5_cf_bank.jsonl.gz" --cf-mix-ratio 0.05 \
  --max-doc-tokens 2048 --max-qa-tokens 1024 --use-eval-packer --doc-pack-order u_shape \
  --lora-r 64 --lora-alpha 128 --lora-dropout 0.05 --teacher-kl-weight 0 \
  --max-steps 180 --grad-accum-steps 16 --fill-grad-accum --save-steps 45 \
  --lr 5e-5 --warmup-ratio 0.05 --weight-decay 0.01 --grad-clip 1.0 \
  --max-abstain-frac 0.036 --anti-refusal-weight 0.15 --anti-refusal-prob 0.50 \
  --plain-anchor-weight 0.40 --plain-anchor-prob 0.50 --plain-anchor-teacher base \
  --plain-anchor-max-new-tokens 48 --output-dir "$OUT" 2>&1 | tee "$OUT/train.log"
```

## Calibration and acceptance

W21 v2 r64 used a separate 37.5% near-miss quota. At 0.015, `cap_post_mix_abstain_pools` reduced 643/16,126 to 235/15,718. Base SFT had priority. Rebuilding the pools leaves zero refusals among 2,400 near-miss rows, yet that pool supplied 1,080 committed microbatches. Only the remaining 1,800 committed examples could contribute refusals. The cumulative runtime ceiling was 43. The summary records 19/2,880 (0.66%), 56 long questions, 9 unfit documents, 4 truncated answers and **zero** runtime cap skips. The ceiling never guaranteed a quota.

Here there is no separate near-miss stream. Seed 53 mixes 6,012 + 480 SFT rows with round(6,492 × 0.05 / 0.95) = 342 CF rows. With 6,475 positives, the pre-loop cap keeps floor(6,475 × 0.036 / 0.964) = 241 refusals, dropping 118. The cap helper receives seed 53 + 193. Before each refusal, `StepWindowCommitTracker` requires (committed refusals + open-window refusals + 1) / (committed total + open-window total + 1) ≤ 0.036. Failed windows roll back. The ratio spans steps.

CPU replay with W21's saved Bolt tokenizer, trainer packing, length checks and 16-row commits gave **100/2,880 (3.47%)** from 2,887 draws with seven cap skips and no packing or length skips. Expect cumulative `kept_abstain` of 24, 46, 76 and 100 at steps 45, 90, 135 and 180. Check `checkpoint_summary.json` in each intermediate directory. The final ceiling is 103. The requested 90–115 band therefore allows 90–103 here. Investigate any drift in hashes, tokenizer, `skip_reasons`, `kept_by_source`, `effective_cf_ratio` or discarded windows. The GPU summary determines actual exposure.

W21 r64 scored 246/500, 2/30 abstentions and 16/470 false abstentions (3.40%) with 0.25/0.65. The r16 control scored 234/500, 7/30 and 14/470 (2.98%) with 0.10/0.50. Rank, seed and anchors differed too. The selected 0.15/0.50 penalizes refusal prefixes on eligible answerable document rows only. Its nominal weight × probability is 0.075 versus 0.1625 and 0.05. It does not select rows.

Both scored 35/40 GenCap. Increase the r64 plain-anchor weight/probability from 0.35/0.45 to 0.40/0.50 as a retention experiment. The trainer accepts 192 (minimum 8), but caches generated token IDs and recomputes teacher and student logits on sampled anchors. A fourfold longer generation limit can increase startup time, step time and peak VRAM. Keep W21's default 48 until a separate same-GPU pilot measures throughput and memory. GenCap itself uses 192.

```bash
python - "$OUT/train_summary.json" <<'PY'
import json, math, sys
s = json.load(open(sys.argv[1]))
assert s["steps"] == 180 and s["total_kept"] == s["committed_text_rag_microbatches"] == 2880
assert s["committed_kv_microbatches"] == s["discarded_nonfinite_windows"] == s["discarded_incomplete_windows"] == 0
assert [s[k] for k in ("pre_cap_total", "pre_cap_abstain", "post_cap_total", "post_cap_abstain")] == [6834, 359, 6716, 241]
assert s["base_vo_fingerprint"]["vo_basis_sha256"] == "48014588a71e62d230d75a1c348d3d2c6a950a74599569ef61ef48b4da70ba99"
assert s["plain_anchor_teacher"] == "base" and s["plain_anchor_cache_size"] == 48
assert s["anti_refusal_applied"] > 0 and s["plain_anchor_applied"] > 0
assert math.isfinite(s["mean_plain_anchor_kl"]) and math.isfinite(s["final_loss"])
print(s["kept_abstain"], s["effective_abstain_ratio"], s["skip_reasons"], s["effective_cf_ratio"])
assert 90 <= s["kept_abstain"] <= 103
PY
```

## Evaluate every saved adapter

Generate the full unmodified LongMemEval-S set with W21 retrieval, then run the official Wu et al. (ICLR 2025) prompts with the local HF judge. Proxy scores cannot qualify a candidate. Use the same adapter for GenCap. Each evaluation gets an unused directory.

```bash
for CKPT in checkpoint-45 checkpoint-90 checkpoint-135 adapter_final; do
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
for name in ("checkpoint-45", "checkpoint-90", "checkpoint-135", "adapter_final"):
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

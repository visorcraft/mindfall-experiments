# Five-layer zero-teacher direct MongrelKV on v44 balanced v3

> **Empirical Verdict (`HYP-037` — RETIRED SCOPE):** Mixed tradeoff, net worse on long-horizon memory (**-13 to -16 Wu 2025 questions**) for **+28.6% larger KV pages** (`5,184` vs `4,032 B/tok`). Layer 22 is a 512-token sliding-window donor: it helped short-range local copying (`+0.0473` `Locked-120` `sym_f1`, `+1` `GenCap`, lower FA) but hurt 2,048-token multi-session retrieval (`Wu 2025`) where Q4-quantized sliding-window keys add local noise without full-context range. **Keep 4-layer `fa_5_11_17_23` (`L23 Q8 + L5/11/17 Q4`, `4,032 B/tok`) as the Bolt champion scope** (already proven at `248/500`, `FA 4.04%`, `Locked-120 0.2625/0.2475` on `s2v6 ckpt80`).

## Paired 4-Layer (`fa_5_11_17_23`) vs 5-Layer (`fa_plus_22`) Results

All LongMemEval-S scores use the official Wu et al. (ICLR 2025) HF `Qwen/Qwen2.5-14B-Instruct` judge (`500/500`, `inv=0`) on matched `mongrel_kv_l23q8_restq4` (`u_shape`, `top_k=8`, `2048` doc tokens):

| Scope (KV Page Size) | Checkpoint | Wu 2025 (`500/500, inv=0`) | `non_abs` | `_abs` (`30`) | FA (`470`) | `GenCap 192` | Canonical `Locked-120` (`sym / ans / abs`) | Extra Cert |
|---|---|---:|---:|---:|---:|---:|---|---|
| **4L `fa_5_11_17_23` (`4,032 B/tok`)** | `ckpt90` | `45.20% (226/500)` | `44.04%` | `63.33% (19/30)` | `13.19%` | `35/40` | `0.1490 / 0.1876 / 0.9833` | HP500 `0.1977`, Unseen OOD PASS |
| **4L `fa_5_11_17_23` (`4,032 B/tok`)** | `ckpt120` | **`46.80% (234/500)`** | **`46.60%`** | `50.00% (15/30)` | `10.43%` | `35/40` | `0.1377 / 0.1967 / 0.9667` | HP500 `0.2402`, Unseen OOD PASS |
| **4L `fa_5_11_17_23` (`4,032 B/tok`)** | `ckpt150` | **`47.20% (236/500)`** | **`46.38%`** | `60.00% (18/30)` | `12.34%` | `35/40` | `0.1192 / 0.2037 / 0.9667` | HP500 `0.2483`, Suite 1 PASS (`arm2/3/4`), Unseen OOD PASS |
| **5L `fa_plus_22` (`5,184 B/tok`, `+28.6%`)** | `ckpt120` | `43.60% (218/500)` (`-16 Qs`) | `43.40%` | `46.67% (14/30)` | `8.51%` | `36/40` (`+1`) | — | — |
| **5L `fa_plus_22` (`5,184 B/tok`, `+28.6%`)** | `ckpt150` | `44.60% (223/500)` (`-13 Qs`) | `44.68%` | `43.33% (13/30)` | `7.23%` | `36/40` (`+1`) | `0.1665 / 0.2081 / 0.9833` (`+0.0473 / +0.0044`) | — |

Train a fresh rank-32 Bolt E4B student on saved answers. Use the original unrotated `nvidia/NVIDIA-Nemotron-3.5-Bolt-E4B-BF16`. Omit `--init-adapter`, `--teacher-adapter` and p10b distillation. Only the retention anchors use the frozen base. See the [machine recipe](direct_r32_fa5_plus22_kv70_text30_v44bal3.json).

Compared with the [four-layer recipe](direct_r32_kv70_text30_v44bal3.md), `fa_plus_22` adds only layer 22 at Q4. The trainer and P5.7 still use a fixed four-layer quantization map for their startup equivalence check. The training and evaluation passes use the requested scope.

**KV70/text30 is the target. The executable split is 68.75% KV and 31.25% text.** The pinned trainer rejects `--text-rag-mix-ratio 0.30` because 0.30 × 16 = 4.8 must be an integer. The nearest supported ratio is 0.3125. Exact 70/30 at accumulation 16 would require a trainer change to vary counts across updates. This recipe keeps the trainer unchanged.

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
OUT="$ROOT/runs/direct_r32_fa5_plus22_kv70_text30_v44bal3"
OOD="$OUT/ood96.jsonl"
U="$ROOT/code_s21/eval_unseen_ood_templates.py"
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

## Prepare the raw QA rows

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

Use one process on one GPU. AdamW uses eight warmup steps and cosine decay toward 10% of peak. The scope selects KV layers. LoRA covers language attention and MLP projections. Quantize layer 23 at eight bits and 5, 11, 17 and 22 at four bits on every KV example.

```bash
python -u "$T/train_approach2_mongrel_kv_lora.py" \
  --model "$B" --scope fa_plus_22 --bf16 --seed 216 \
  --train-data "$V/p4_approach1_sft_v44_balanced_v3_docs_train.jsonl.gz" "$OOD" \
  --extra-sft-jsonl "$V/multidoc_conflict_sft_v2.jsonl" --extra-sft-upsample 2 \
  --cf-train-data "$D/v5_data/v5_cf_docs_train.jsonl" \
  --cf-bank-data "$D/v5_data/v5_cf_bank.jsonl.gz" --cf-mix-ratio 0.115 --cf-unlikelihood-weight 0.10 \
  --text-rag-mix-ratio 0.3125 --require-document-memory --max-abstain-frac 0.046 \
  --quantize-kv-prob 1.0 --quantize-kv-layer-bits 23:8,5:4,11:4,17:4,22:4 \
  --max-doc-tokens 2048 --max-qa-tokens 1024 --use-eval-packer \
  --doc-pack-order u_shape --doc-pack-order-prob 0.9 --u-shape-pad-distractors-to 8 \
  --u-shape-pad-prob 0.85 --u-shape-pad-gold-rank0-prob 0.85 \
  --lora-r 32 --lora-alpha 64 --lora-dropout 0.05 --teacher-kl-weight 0 \
  --max-steps 150 --save-steps 30 --grad-accum-steps 16 --fill-grad-accum \
  --lr 5e-5 --warmup-ratio 0.05 --weight-decay 0.01 --grad-clip 1.0 --global-attn-lr-mult 1 \
  --plain-anchor-weight 0.10 --plain-anchor-prob 0.35 --plain-anchor-teacher base \
  --empty-anchor-weight 0.25 --empty-anchor-base-teacher --anchor-prob 0.35 \
  --symbol-loss-weight 3.5 --anti-bare-cite-eos-weight 0.35 --anti-bare-cite-cf-prob 0.30 \
  --anti-refusal-weight 0.10 --anti-refusal-prob 0.50 --output-dir "$OUT" 2>&1 | tee "$OUT/train.log"
```

## Calibration and acceptance

`build_step_route_schedule` assigns text to valid one-based slots floor(j × 16 / 5) for j = 1 through 5, giving **3, 6, 9, 12, 16**. Skips leave the slot open. Each committed update contributes 11 KV and five text examples. Across 150 updates that gives 1,650 KV and 750 text.

Seed 216 was selected for exposure. With no example limit, 6,012 + 96 + 2 × 240 = 6,588 SFT rows yield round(6,588 × 0.115 / 0.885) = 856 v5 rows. `cap_post_mix_abstain_pools` at seed 409 keeps floor(7,085 × 0.046 / 0.954) = 341 of 359 refusals. This leaves 7,426 of 7,444 rows. The tracker permits each refusal only when the cumulative fraction including that draw and the open window stays at or below 0.046. Discarded windows roll back. The ceiling is 110, with no minimum guarantee.

CPU replay used the W21 Bolt tokenizer (`tokenizer.json` SHA-256 `cc8d3a0ce36466ccc1278bf987df5f71db1719b9ca6b4118264f45cb627bfe0f`), trainer mixer, packing, padding, citation and length checks, and finite 16-row commits. **2,404 draws gave 2,400 kept, 101 refusals (4.21%), four cap skips and zero pack or length skips.** Expect 101 answerable twins and 82 refusal twins. Cumulative refusals at steps 30/60/90/120/150 were 21/38/54/79/101.

| v5 source | KV | Text | Total |
| --- | ---: | ---: | ---: |
| current_a | 55 | 26 | 81 |
| override_b | 63 | 20 | 83 |
| historical_a | 36 | 21 | 57 |
| alt_c | 35 | 29 | 64 |
| Total | 189 | 96 | 285 |

The mixer samples rows independently. Only **three** scenario IDs have both current and override rows in this replay. Requiring 80 complete pairs would need scenario-aware sampling or a different input. The 285 v5 rows (11.875%) exclude 32 raw QA examples (21 KV, 11 text). All 32 resolve forbidden targets. The combined exposure is 317/2,400 (13.21%).

Use 0.10 as a conservative starting coefficient. Only non-abstaining raw QA with documents and forbidden values qualifies. The trainer protects gold next tokens and EOS, averages −log(max(1 − p, 1e-6)) over banned IDs and then positions, adds 0.10 times that mean to the example loss and divides accumulated gradients by 16 before clipping. The direct coefficient per eligible example is 0.00625 before clipping. No CPU replay establishes retention, refusal accuracy or swap gains. Check for the previous 8.3% false-abstention regression on the full judge.

```bash
python - "$OUT" <<'PY'
import json, math, sys
from pathlib import Path
out = Path(sys.argv[1])
for step, expected in [(30, 21), (60, 38), (90, 54), (120, 79)]:
    c = json.loads((out / f"checkpoint-{step}/checkpoint_summary.json").read_text())
    assert c["step"] == step and c["kept_abstain"] == expected
    assert c["committed_kv_microbatches"] == 11 * step and c["committed_text_rag_microbatches"] == 5 * step
s = json.loads((out / "train_summary.json").read_text())
assert s["scope"] == "fa_plus_22" and s["layers"] == [5, 11, 17, 22, 23]
assert s["quantize_kv_layer_bits"] == "23:8,5:4,11:4,17:4,22:4"
assert s["steps"] == 150 and s["total_sampled"] == 2404 and s["total_kept"] == 2400
assert s["committed_kv_microbatches"] == 1650 and s["committed_text_rag_microbatches"] == 750
assert s["quantize_kv_bit_counts"] == {"mixed_explicit": 1650}
assert s["discarded_nonfinite_windows"] == s["discarded_incomplete_windows"] == 0
assert s["teacher_kl_weight"] == s["p10b_distill_logit_weight"] == s["p10b_distill_attn_weight"] == 0
assert s["base_vo_fingerprint"]["vo_basis_sha256"] == "48014588a71e62d230d75a1c348d3d2c6a950a74599569ef61ef48b4da70ba99"
assert [s[k] for k in ("pre_cap_total", "pre_cap_abstain", "post_cap_total", "post_cap_abstain")] == [7444, 359, 7426, 341]
assert s["skip_reasons"] == {"abstain_cap_exceeded": 4} and s["kept_abstain"] == 101
k = s["kept_by_source"]
assert sum(v for key, v in k.items() if key.startswith("cf:")) == 285
assert [k["cf:" + x] for x in ("current_a", "override_b", "historical_a", "alt_c")] == [81, 83, 57, 64]
assert k["w21_nearmiss_pos_twin"] == 101 and k["w21_nearmiss_abs_twin"] == 82
assert k["step2_ood_prior_override"] == s["cf_unlikelihood_applied"] == 32
assert s["plain_anchor_teacher"] == "base" and s["empty_anchor_base_teacher"]
assert min(s["plain_anchor_applied"], s["empty_anchor_applied"], s["anti_refusal_applied"]) > 0
assert all(math.isfinite(s[x]) for x in ("final_loss", "mean_plain_anchor_kl", "mean_empty_anchor_kl"))
PY
```

Investigate any drift before qualification. Treat GPU summaries as the observed counts. The trainer saves the last update as `adapter_final` only.

## Evaluate every saved adapter

Start with step 150, then 120 and 90. Run 60 and 30 for comparison. Use the shipped KV arm for full LongMemEval-S and the official Wu et al. (ICLR 2025) HF judge. Keep fresh directories for every evaluation.

LongMemEval-S and HP500 both resolve `mongrel_kv_l23q8_restq4` from the scope, including layer 22 at Q4. Suite 1 keeps the literal `top17_23` labels for arms 1 through 3 even with five layers. Check the report scope. Its other labels are `arm0_mem_off` and `arm4_dual_channel_literal_plus_mongrel_kv_bf16`.

Suite 1 defaults select just four conditions present in these manifests. The inline launcher expands the condition list for this process only. CPU selection verified 100 matched scenarios × 12 conditions per split. Use the compatibility override only with the hashed legacy untagged pocket and reader above. Report arm1 unguarded separately. Arms 2 and 3 are front-gated standalone KV (BF16 and INT8), and arm4 adds the literal channel. The Suite 1 runner has no mixed-bit arm. Unseen OOD tests unguarded BF16 and shipped mixed bits.

```bash
for CKPT in adapter_final checkpoint-120 checkpoint-90 checkpoint-60 checkpoint-30; do
  A="$OUT/$CKPT"
  E="$OUT/eval/$CKPT"
  mkdir -p "$OUT/eval"
  mkdir "$E"
  python "$T/eval_longmemeval_s.py" --model "$B" --adapter-path "$A" \
    --dataset-path "$L" --retriever-dir "$R" --arms mongrel_kv_l23q8_restq4 \
    --scope fa_plus_22 --pack-order u_shape --top-k 8 --max-doc-tokens 2048 \
    --max-new-tokens 128 --max-examples 0 --seed 42 --bf16 --output-dir "$E/lme"
  python "$T/eval_longmemeval_s.py" --dataset-path "$L" \
    --judge-predictions "$E/lme/longmemeval_s_traces.jsonl" --judge-backend hf \
    --judge-model Qwen/Qwen2.5-14B-Instruct --judge-arms mongrel_kv_l23q8_restq4 \
    --judge-baseline-arm mongrel_kv_l23q8_restq4 --bf16 --output-dir "$E/judge"
  python "$T/eval_general_capability.py" --model "$B" --adapter-path "$A" \
    --label "$CKPT" --max-new-tokens 192 --bf16 --out-dir "$E/gencap"
  python "$T/approach2_p57_dual_channel.py" --model "$B" --adapter-path "$A" \
    --scope fa_plus_22 --locked-eval "$D/locked_120_chat.jsonl" \
    --corpus "$D/p2_locked_eval_v1_corpus.jsonl.gz" --retriever-dir "$R" \
    --retrieval-manifest "$D/locked_120_rust_tiered_v1.jsonl" \
    --locked-top-k 8 --locked-max-doc-tokens 2048 --locked-max-new-tokens 256 \
    --suite2-chat-template --suite2-pack-order u_shape --suite2-constrain-citations \
    --suite2-fast-arms --suite2-skip-int8 --suite2-layer-bits l23q8_restq4=23:8,5:4,11:4,17:4,22:4 \
    --bf16 --suite2-only --output-dir "$E/locked120"
  python -c "
import sys
sys.path.insert(0, sys.argv.pop(1))
import approach2_p57_dual_channel as p
args = p.build_arg_parser().parse_args()
p.DEFAULT_EVAL_CONDITIONS = tuple(sorted({r['condition'] for r in p.iter_jsonl(p.Path(args.eval_same))}))
assert len(p.DEFAULT_EVAL_CONDITIONS) == 12
p.run_p57(args)" \
    "$T" --model "$B" --adapter-path "$A" --scope fa_plus_22 \
    --pocket-ckpt "$ROOT/ckpts/p53c/out/pocket_emulator_384.pt" \
    --reader-ckpt "$ROOT/ckpts/v62/out/span_reader_v61.pt" --allow-unmatched-pocket \
    --eval-same "$D/v5_data/v5_cf_eval_same_dist.jsonl" --eval-ood "$D/v5_data/v5_cf_eval_ood_format.jsonl" \
    --bank-data "$D/v5_data/v5_cf_bank.jsonl.gz" --max-scenarios 100 --seed 42 \
    --abstain-threshold 0.50 --bf16 --output-dir "$E/suite1"
  python "$T/eval_external_public_suite.py" --eval --benchmark hotpotqa \
    --manifest "$D/hotpotqa_500.jsonl" --model "$B" --adapter-path "$A" --retriever-dir "$R" \
    --arms prompt_text_rag,mongrel_kv_l23q8_restq4 --scope fa_plus_22 --pack-order u_shape \
    --top-k 8 --max-doc-tokens 2048 --max-new-tokens 128 --max-examples 500 \
    --checkpoint-every 50 --n-boot 2000 --bf16 --seed 42 --output-dir "$E/hp500"
  python "$U" --mindfall-dir "$ROOT/mindfall" --model "$B" --adapter-path "$A" \
    --scope fa_plus_22 --kv-quant both --seed 20261227 --output "$E/unseen.json"
done
```

## Promotion gates

Carry over the reference Wu25 floor of 247/500, **500/500 valid and inv=0**, _abs ≥9/30, FA ≤5% (at most 23/470) and GenCap ≥36/40. Require canonical Locked-120 ansF1 ≥0.315 and symF1 ≥0.3293 on the same checkpoint. Compare HP500 answer F1, EM and retrieval coverage for both arms. No HP500 score floor was specified.

Require all 12 conditions on both Suite 1 splits. Check the built-in P5.7 verdict for each standalone arm, including current and override ≥0.90, strict paired swap ≥0.85, memory-off equivalence, boundary leaks and both defense-in-depth checks. Inspect per-condition leaks and compare with the prior 37/50 swap baseline, accounting for the larger sample. Require both strict Unseen verdicts. Reject partial or invalid runs and rerun affected evaluations in fresh directories.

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
    assert all(r["scope"] == "fa_plus_22" for r in (cfg, locked, suite, hp["run_config"], u))
    assert cfg["adapter_sha256"] and all(x["adapter_sha256"] == cfg["adapter_sha256"]
        for x in (g, locked, suite, hp["run_config"], u["adapter"]))
    assert g["total"] == 40 and hp["summary"]["n_evaluated"] == 500
    assert hp["run_config"]["retriever_sha256"] == cfg["retriever_sha256"]
    assert all(hp["summary"]["arms"][a]["n"] == 500 for a in (kv, "prompt_text_rag"))
    l = locked["suite2_locked_120_chat"]
    a = l["arms"]["locked_arm5_mongrel_kv_fa_plus_22_l23q8_restq4"]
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
        key = "arm1_unguarded_unseen_fa_plus_22_" + bits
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

## Adapt to another base

Use the [family profiles](../README.md#adapting-the-recipe) and the machine presets as porting guidance. For Qwen4-35B-A3B, train QSA Q/K/V/O only, freeze experts, router, indexer and CPU-offloaded PLE embeddings, and set reasoning effort off. For Cascade 3-30B-A3B, target attention Q/K/V/O, freeze Mamba recurrent projections, router and experts, and disable thinking without a reasoning-effort argument.

For either family or another model, port the Bolt-specific controller, KV extraction, quantization and prediction code to that architecture. Map actual attention layers, verify positional offsets, KV shapes, memory-off equivalence, chat formatting, EOS and citation handling. Check trainable parameters and the frozen anchors. Replay all inputs and the cap with the target tokenizer, then pilot memory and throughput. Preserve the zero-teacher objective and rerun every gate.

## Preserve the run

Keep the worker original plus two independent durable copies, one off-host. Copy each checkpoint as it closes. Include adapter weights, configs, tokenizer, fingerprints, training summaries, logs, prediction and judge traces, reports, code revision, environment versions, exact commands, recipe and input hashes. Keep audited data and model snapshots in approved storage. Generate a relative SHA-256 manifest on the source, verify every file at both destinations and test restoring the selected adapter before promotion or worker teardown. Preserve failed runs for comparison. Keep raw paths and private records out of the public registry.

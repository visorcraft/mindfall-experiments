# Cascade 3 C2B on v44 balanced v3

[Recipe index](../README.md) · [Machine recipe](c2b_v44bal3.json)

**Untrained proposal.** Keep [C2A](c2a_w21_antifa_v2.md)'s C1C checkpoint-60 initialization, 90-step schedule and anti-refusal losses. Run continuously with seed 6244. Do not replay the accidental restart. Replace v43 and the separate W21 stream with the audited 6,012 rows, including 2,698 W21 rows and 299 hard abstention twins. Mix in the 240 conflict rows twice and keep the original v5 CF train and bank pair.

## Lineage and scope

Use `nvidia/Nemotron-Labs-Cascade-3-30B-A3B` in BF16, thinking disabled, no reasoning-effort argument, EOS 11. Follow the C1C adapter config over the generic attention-only family preset. Train 47 LoRA modules (2,129,152 parameters, dropout 0, no bias). Attention q/k/v/o_proj at layers 5, 12, 19, 26, 33 and 42 use rank 8 and alpha 16. Only in_proj in each of 23 Mamba-2 blocks uses rank 4 and alpha 8. Freeze all base weights including experts, router, conv1d, out_proj, A_log and dt_bias.

Use hybrid-state VJP with cache-safe MoE and Mamba scan checkpointing. Quantize KV with probability 0.85 in symmetric groups of 32, K8V4 except K4V8 at layer 5. CHSP v2 also stores recurrent state as int8_g32, preserving convolution state. Stage the v2-aware hybrid_eval_suite.py from code_c2a. The older evaluator lacks the environment switch.

Use saved-answer CE, symbol weight 2.5, teacher KL = priv_kl = same-path KL = 0, both concise losses off. Keep Brier, token-two margin, anti-bare-citation EOS and long-answer protection as specified below. Use 48 plain anchors (192 tokens), stock empty teacher, anchor probability 0.35. The recorded defaults are 1,536 document and 768 QA tokens, required system prompt, normalized headers, u_shape probability 0.90, padding to eight with probability 0.80 and gold rank zero probability 0.80, weight decay 0.01 and gradient clipping 1.0.

## Refusal penalties

The C2A log records these 12 multi-token entries. Preserve the pivot and penalize only the suffix, including its initial space where present. The JSON retains the exact strings.

| ul_k | Full prefix | Penalized suffix |
| ---: | --- | --- |
| 0 | `I do not have access to personal information` | ` do not have access to personal information` |
| 0 | `I don't have access to your personal information` | ` don't have access to your personal information` |
| 0 | `I cannot access your personal information` | ` cannot access your personal information` |
| 0 | `As an AI, I do not have access to personal information` | ` an AI, I do not have access to personal information` |
| 5 | `Based on the provided context, I cannot determine` | ` I cannot determine` |
| 2 | `The provided context does not contain` | ` does not contain` |
| 2 | `The provided context does not include` | ` does not include` |
| 1 | `The context does not contain` | ` does not contain` |
| 0 | `I'm sorry, but I don't have` | `'m sorry, but I don't have` |
| 0 | `I'm sorry, but I cannot` | `'m sorry, but I cannot` |
| 0 | `I'm unable to determine` | `'m unable to determine` |
| 0 | `I’m unable to determine` | `’m unable to determine` |

## Trainer requirement

`cascade3_c2a_pipeline.py` invokes `code_c2a/cascade3_c2a_s2.py`. The surviving launcher, command log and parsed summary establish the historical flags. The trainer source was missing from the backup. Neither `cascade3_clean_and_c1b.py` nor `cascade3_c1d_s2.py` implements this exact loss and cap combination. Stage the original trainer before replay.

## Worker setup

Export ROOT as an absolute worker root. Use fresh run directories, the pinned adapters and the original tokenizer. Verify stored bytes against the JSON hashes. In staged certification scripts, rebase both the fixed ROOT and sys.path insertion to this worker. Run the following blocks in one Bash shell.

```bash
set -euo pipefail
cd "${ROOT:?Set ROOT first}"
export PYTHONPATH="$ROOT/code_c2a"
sha256sum --check - <<'SHA'
376c0f33047412db1a3d0594cec52c76ce21d42b361493ef9413d70722756626  data/v44_balanced_v3/p4_approach1_sft_v44_balanced_v3_docs_train.jsonl.gz
5d9f4d943ba03b55969a2e6929599106ea1b6ab55d07d0513535bf333f8d2094  data/v5_data/v5_cf_train.jsonl
89b7d962e6895dd16b6d13f55a83cc9227b6b97f5105c347face22b4b239c76f  data/v5_data/v5_cf_bank.jsonl.gz
1df78ad39bec9a91b44852113d6bb801c292f16cedf797659cb977fe5d048e8e  data/v44_balanced_v3/multidoc_conflict_sft_v2.jsonl
87573653eb93bd2e949bcaff033367ceb25cc3508d710bdbd66aef117745689e  adapters/c1c_ckpt60/adapter_model.safetensors
SHA
```

## CPU calibration and launch check

The archived S2 loader accepts an extra path list and repeats rows before CF mixing. Both Cascade predecessors forward these options. The C2A summary has extra_sft_jsonl=[] and extra_sft_upsample=1, so it cannot prove that nonempty extras reach the loader. The proposed direct flags below are conditional on that check. Do not merge or add another W21 stream.

Using the archived shared loader with seed 6245 reproduced the C2A restart's 15,580 answerable rows and 317 retained abstentions. With seed 6244 the new mix has 6,492 SFT + 342 CF, including 494 abstentions. For 6,340 answerables, retain floor(6340 × cap / (1 − cap)). These are pool estimates before packing and resampling.

| Cap | Retained abstentions | Pool size | Expected draws in 1,440 |
| ---: | ---: | ---: | ---: |
| 0.020 | 129 | 6,469 | 28.72 |
| 0.025 | 162 | 6,502 | 35.88 |
| 0.030 | 196 | 6,536 | 43.18 |

Choose **0.020** because the near-miss twins already give strong refusal supervision. Keep all 12 penalties active. CPU counts cannot predict FA or _abs. Check both at 30, 60 and 90 before changing the cap.

Export RECIPE as the absolute path to the companion JSON. Run this check on the staged worker. Inspect the printed loader call and cap logic. Stop unless train_data, extra_sft_jsonl and extra_sft_upsample are forwarded, zero quota disables the separate pool and the cap applies to the mixed pool. Confirm the startup counts and all 12 pivots before continuing.

```bash
python - "$PYTHONPATH/cascade3_c2a_s2.py" "${RECIPE:?Set RECIPE first}" <<'PY'
import argparse, ast, json, os, sys
from pathlib import Path
from train_approach2_mongrel_kv_lora import build_mongrel_kv_sft_examples, _is_abstention_example
src = Path(sys.argv[1]).read_text()
calls = [c for c in ast.walk(ast.parse(src)) if isinstance(c, ast.Call)]
recipe = json.loads(Path(sys.argv[2]).read_text())
parser = argparse.ArgumentParser(allow_abbrev=False)
for call in calls:
    if ast.unparse(call.func).endswith(".add_argument"):
        options = {k.arg: ast.literal_eval(k.value) for k in call.keywords
                   if k.arg in ("action", "choices", "required", "nargs")}
        for k in call.keywords:
            if k.arg == "type":
                options["type"] = {"int": int, "float": float, "str": str}[ast.unparse(k.value)]
        parser.add_argument(*(ast.literal_eval(a) for a in call.args), **options)
args = parser.parse_args([os.path.expandvars(x) for x in recipe["commands"]["train"][1:]])
assert args.extra_sft_upsample == 2 and args.max_abstain_frac == 0.02
assert not args.nearmiss_prose_qa_jsonl and args.nearmiss_prose_qa_batch_fraction == 0
load, = [c for c in calls if ast.unparse(c.func).endswith("build_mongrel_kv_sft_examples")]
print(ast.unparse(load))
kw = {a.arg: ast.unparse(a.value) for a in load.keywords}
assert "train_data" in ast.unparse(load)
assert "extra_sft_jsonl" in kw["extra_sft_paths"]
assert "extra_sft_upsample" in kw["extra_sft_upsample"]
for line in src.splitlines():
    if any(k in line for k in ("max_abstain_frac", "max_abs", "nm_quota")):
        print(line)
rows = build_mongrel_kv_sft_examples(
    list(map(Path, args.train_data)),
    cf_train_path=Path(args.cf_train_data),
    cf_bank_path=Path(args.cf_bank_data),
    cf_mix_ratio=args.cf_mix_ratio, seed=args.seed,
    extra_sft_paths=list(map(Path, args.extra_sft_jsonl)), extra_sft_upsample=args.extra_sft_upsample)
n = sum(not _is_abstention_example(r) for r in rows)
assert (len(rows), n) == (6834, 6340)
assert [int(n*f/(1-f)) for f in (.02, .025, .03)] == [129, 162, 196]
PY
```

## Training commands

```bash
python -u "$ROOT/code_c2a/cascade3_c2a_s2.py" \
  --model-path "$ROOT/models/cascade3_30b_a3b" \
  --init-adapter "$ROOT/adapters/c1c_ckpt60" \
  --train-data "$ROOT/data/v44_balanced_v3/p4_approach1_sft_v44_balanced_v3_docs_train.jsonl.gz" \
  --cf-train-data "$ROOT/data/v5_data/v5_cf_train.jsonl" \
  --cf-bank-data "$ROOT/data/v5_data/v5_cf_bank.jsonl.gz" \
  --extra-sft-jsonl "$ROOT/data/v44_balanced_v3/multidoc_conflict_sft_v2.jsonl" \
  --extra-sft-upsample 2 \
  --nearmiss-prose-qa-batch-fraction 0 \
  --cf-mix-ratio 0.05 \
  --max-abstain-frac 0.02 \
  --max-steps 90 \
  --save-steps 30 \
  --grad-accum-steps 16 \
  --attn-lr 1e-5 \
  --mamba-lr 4e-6 \
  --warmup-ratio 0.10 \
  --quantize-kv-prob 0.85 \
  --privileged-clean-support-kl-weight 0.0 \
  --same-path-rag-kl-weight 0.0 \
  --hard-pos-brier-weight 0.25 \
  --hard-pos-brier-post-cite-weight 0.35 \
  --hard-pos-anti-refusal-ul-weight 0.40 \
  --anti-refusal-include-access-phrases \
  --abstain-brier-weight 0.25 \
  --abstain-token2-margin-weight 0.30 \
  --anti-bare-cite-eos-weight 0.50 \
  --symbol-loss-weight 2.5 \
  --concise-prose-onset-weight 0.0 \
  --concise-prose-direct-eos-weight 0.0 \
  --long-ans-anti-eos-weight 0.20 \
  --long-ans-anti-eos-min-words 9 \
  --base-kl-anchor-weight 0.15 \
  --empty-anchor-base-teacher \
  --plain-anchor-weight 0.20 \
  --plain-anchor-max-new-tokens 192 \
  --seed 6244 \
  --output-dir "$ROOT/runs/cascade3_c2b_v44bal3/train"
```

## Evaluation

The original pipeline evaluates 90, 60, 30 in that order. Use a distinct directory per checkpoint. Run the HF judge against both arms and check the coverage fields directly. The wrapper can warn and still select an incomplete report. Run certification only on the selected candidate. Its label and output directory must match that adapter.

The example selects ckpt90. For the earlier saves set TAG to ckpt60 or ckpt30 and ADAPTER to the corresponding train/checkpoint-60 or train/checkpoint-30 directory.

```bash
TAG=ckpt90
ADAPTER="$ROOT/runs/cascade3_c2b_v44bal3/train/adapter_final"
MINDFALL_CHSP_V2=1 python -u "$ROOT/code_c2a/hybrid_eval_suite.py" \
  --family cascade3 \
  --benchmark locked120 \
  --model-path "$ROOT/models/cascade3_30b_a3b" \
  --adapter-path "$ADAPTER" \
  --arms prompt_text_rag,chsp_k8v4_l5k4v8 \
  --locked-eval "$ROOT/data/locked_120_chat.jsonl" \
  --retrieval-manifest "$ROOT/data/locked_120_rust_tiered_v1.jsonl" \
  --manifest "$ROOT/manifests/p2_locked_eval_v1_corpus.jsonl.gz" \
  --max-doc-tokens 2048 \
  --max-new-tokens 256 \
  --output-dir "$ROOT/runs/cascade3_c2b_v44bal3/eval/locked120_${TAG}_chspv2"

MINDFALL_CHSP_V2=1 python -u "$ROOT/code_c2a/hybrid_eval_suite.py" \
  --family cascade3 \
  --benchmark gencap \
  --model-path "$ROOT/models/cascade3_30b_a3b" \
  --adapter-path "$ADAPTER" \
  --arms prompt_text_rag \
  --output-dir "$ROOT/runs/cascade3_c2b_v44bal3/eval/gencap_${TAG}"

MINDFALL_CHSP_V2=1 python -u "$ROOT/code_c2a/hybrid_eval_suite.py" \
  --family cascade3 \
  --benchmark longmemeval \
  --model-path "$ROOT/models/cascade3_30b_a3b" \
  --adapter-path "$ADAPTER" \
  --arms prompt_text_rag,chsp_k8v4_l5k4v8 \
  --retriever-dir "$ROOT/ckpts/p2_retriever" \
  --top-k 8 \
  --max-doc-tokens 2048 \
  --max-new-tokens 128 \
  --max-examples 500 \
  --output-dir "$ROOT/runs/cascade3_c2b_v44bal3/eval/lme500_${TAG}_chspv2"

python -u "$ROOT/code_c2a/eval_longmemeval_s.py" \
  --judge-predictions "$ROOT/runs/cascade3_c2b_v44bal3/eval/lme500_${TAG}_chspv2/longmemeval_s_traces.jsonl" \
  --judge-backend hf \
  --judge-model Qwen/Qwen2.5-14B-Instruct \
  --judge-arms prompt_text_rag,chsp_k8v4_l5k4v8 \
  --judge-baseline-arm prompt_text_rag \
  --bf16 \
  --output-dir "$ROOT/runs/cascade3_c2b_v44bal3/eval/judge_${TAG}_qwen14b"

MINDFALL_CHSP_V2=1 python -u "$ROOT/code_c2a/hybrid_eval_suite.py" \
  --family cascade3 \
  --benchmark hotpotqa \
  --model-path "$ROOT/models/cascade3_30b_a3b" \
  --adapter-path "$ADAPTER" \
  --arms prompt_text_rag,chsp_k8v4_l5k4v8 \
  --retriever-dir "$ROOT/ckpts/p2_retriever" \
  --top-k 8 \
  --max-doc-tokens 2048 \
  --max-new-tokens 128 \
  --max-examples 500 \
  --output-dir "$ROOT/runs/cascade3_c2b_v44bal3/eval/hotpot500_$TAG" \
  --manifest "$ROOT/data/hotpotqa_500.jsonl"

python -u "$ROOT/runs/c2a_suite1_and_chsp_v2_parity.py" \
  --adapter-path "$ADAPTER" \
  --output-dir "$ROOT/runs/cascade3_c2b_v44bal3/eval/cert_suite1_chsp_v2_$TAG" \
  --label "c2b_$TAG"
```

## Promotion gates

Require all checks on one checkpoint. Use the [Bolt reference floors](../bolt/direct_r32_kv70_text30_v44bal3.md) provisionally for Wu and Locked. Keep raw reports, predictions, input hashes and adapter identity.

1. LongMemEval-S must have 500 unique questions per arm, 500 valid Wu 2025 judgments and inv=0. Require CHSP ≥247/500, _abs ≥9/30 and FA ≤5% (≤23/470). Report paired changes against text RAG and C2A.
2. Require GenCap ≥36/40 and all 120 canonical u_shape cases with answer F1 ≥0.315 and symbol F1 ≥0.3293. Report abstention accuracy and invalid citations.
3. Require 50 matched scenarios × 12 conditions on both same_dist and ood_format. Report v5 and literal v6 separately for memory off, unguarded v1/v2 and front-gated v2. Check current and override ≥90%, strict paired swap ≥85%, memory-off equivalence, zero retire/unauthorized leaks, zero forged citations and zero leaks on both adversarial and forged-header probes (100 each per split). Keep unguarded failures visible and block unrestricted use.
4. Require a passing CHSP v2 verdict on eight distinct Locked documents of at least 512 tokens. Require Rust codec bit equality, M-matched FP versus native split cosine ≥0.99999, zero maximum difference and 8/8 top-1, identical fresh/reused v2 and failed attention-only controls. V2 versus v1 needs minimum cosine ≥0.993, mean ≥0.996 and ≥7/8 top-1. Minimum v2 versus native must reach 0.990.
5. Complete HotpotQA-500 on both arms with identical retrieval. Compare F1, EM, contains-gold and retrieval coverage with C2A under the same protocol. Review regressions before promotion. No separate numeric Hotpot floor was supplied.

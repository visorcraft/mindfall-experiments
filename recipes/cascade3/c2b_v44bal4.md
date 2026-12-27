# Cascade 3 C2B on v44 balanced v4

[Recipe index](../README.md) · [Machine recipe](c2b_v44bal4.json)

**Untrained proposal.** Use v4 only (`ood288` excluded; chat-only trainer) and a fresh `cascade3_c2b_v44bal4` run. The recovered trainer, launcher, evaluator, restart history and paired C2A traces inform this design. CPU checks establish parser and pool behavior. They cannot predict benchmark gains.

## Why this run

* CHSP improved from 227 to 236 correct out of 500 between steps 60 and 90. FA fell from 88 to 72 of 470 while judged unanswerables fell from 22 to 20 of 30. **20/30 clears 9/30.** Seven misses substitute related facts or supply missing values. Three explicitly hedge or refuse despite negative judgments. Keep the canonical abstention Brier and token-two margin. Test a modest cap reduction to 0.015 with near-miss pairs and track both error directions.
* Only 21/72 CHSP and 25/78 text FA outputs start with a logged prefix. The extra five suffixes below cover 12 more CHSP openings. Many denials follow valid evidence summaries. Never suppress neutral “I can see” or “Based on” openings. Audit late denials and partial answers separately from official FA.
* Two CHSP FA flags got judge credit. Another 184 answerable errors had no FA flag, including 65 temporal, 44 multi-session, 34 updates and 21 preferences. Of 22 RAG-only wins, just two were flagged CHSP FA. Keep all 2,698 W21 rows once, including 299 pairs, plus 240 latest-value, temporal and override examples repeated twice. Prioritize required evidence IDs during packing, skip rows missing cited or required blocks after reordering and pass verified fact spans into copy weighting. Use the evaluation document budget of 2,048. Check peak memory on the worker before the full run.
* Locked symbol/answer F1 was 0.2021/0.2023. Git and SWE scored zero symbols on 25 of 35 scorable rows. V3 has 31 Git, 156 SWE and 11 exact-copy rows. V4 has 531, 608 and 540 respectively. It removes 159 rows and adds 1,600, with no dedicated formal repair. Retain the manifest and its license attribution. Exclude the 576 raw-QA OOD rows because this trainer always builds chat prompts. Keep the v5 train/bank pair and reserve both v5 evaluation splits.
* Increase copied-symbol weight from 2.5 to 3.0 and turn off long-answer anti-EOS (464 events on the restart). Median Locked output was 66 words versus 49 gold. Keep bare-citation protection. The concise heads filter on four absent prose sources. Leave them off. Monitor truncation and precision as well as recall.
* Keep C1C checkpoint-60 for a controlled lineage despite its reported 48.5% FA. There is no matched initialization ablation. Keep the anchor settings and learning rates given 38/40 GenCap at both saves. Run 90 continuous updates with seed 6244. C2A restarted from adapter weights at step 60 with seed 6245 and a fresh 30-step schedule. Do not use its auto-resume or best-Wu selector.

## Lineage and scope

Use `nvidia/Nemotron-Labs-Cascade-3-30B-A3B` in BF16, thinking disabled, no reasoning-effort argument, EOS 11. Follow the C1C adapter config over the generic attention-only family preset. Train 47 LoRA modules (2,129,152 parameters, dropout 0, no bias). Attention q/k/v/o_proj at layers 5, 12, 19, 26, 33 and 42 use rank 8 and alpha 16. Only in_proj in each of 23 Mamba-2 blocks uses rank 4 and alpha 8. Freeze all base weights including experts, router, conv1d, out_proj, A_log and dt_bias.

Use hybrid-state VJP with cache-safe MoE and Mamba scan checkpointing. Quantize KV with probability 0.85 in symmetric groups of 32, K8V4 except K4V8 at layer 5. CHSP v2 also stores recurrent state as int8_g32, preserving convolution state. Stage the v2-aware hybrid_eval_suite.py from code_c2a. Both recovered evaluator filenames have identical bytes. Only evaluation quantizes FP32 recurrent tensors. Training applies KV noise only.

Use saved-answer CE, symbol weight 3.0, teacher KL = priv_kl = same-path KL = 0, both concise losses off. Keep Brier, token-two margin and anti-bare-citation EOS as specified below. Use 48 plain anchors (192 tokens), stock empty teacher, anchor probability 0.35. The recorded defaults are 768 QA tokens, required system prompt, normalized headers, u_shape probability 0.90, padding to eight with probability 0.80 and gold rank zero probability 0.80, weight decay 0.01 and gradient clipping 1.0.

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

## Recovered trainer and required staging edits

S2 lines 425-450 forward both extra options, repeat extras before CF mixing and cap the combined pool. A separate near-miss file would be capped independently and stratified. Supply none and set its quota to zero. Lines 534-582 consume shuffled rows sequentially and skip unusable packs. The cap is neither a batch quota nor a bound on generated refusals.

Lines 684-747 apply Brier at onset and eligible post-citation positions, with relative post-citation weight 0.35. The abstention weight is `--abstain-brier-weight`. There is no W20 alias or refusal sampling probability. For answerables, 0.40 scales both onset UL and one rotating teacher-forced prefix UL. The latter starts at token index `ul_k + 1` and uses detached document state. It does not search generated text. The access switch defaults true. Generic teacher KL computes logits without adding its own loss. Keep it zero.

Append these exact neutral preambles and continuations to the eight local entries. Four more come from the shared helper. Verify 17 distinct entries, the 12 logged pivots above and the five decoded suffixes below with the original fast tokenizer. Stop on any merged boundary that changes a suffix.

| Preserved preamble | Penalized suffix |
| --- | --- |
| `Based on the context, I` | ` cannot determine` |
| `Based on the context, I` | ` don't have information` |
| `Based on the conversation history, I` | ` don't see` |
| `Based on the context provided, I` | ` don't see` |
| `I'm sorry, but the provided context` | ` does not contain` |

## Worker setup and CPU replay

Export ROOT and RECIPE as absolute paths to the worker root and companion JSON. Stage the recovered files, the pinned shared loader and its training and evaluation dependencies in code_c2a. Run the blocks in one Bash shell. The source hashes apply before patching. Keep the staged hashes with the run.

```bash
set -euo pipefail
cd "${ROOT:?Set ROOT first}"
export PYTHONPATH="$ROOT/code_c2a"
sha256sum --check - <<'SHA'
af971c0f1effac90e8ccb7dc20d655784ac1889e7a3a011e7ac27836b5af369c  data/v44_balanced_v4/p4_approach1_sft_v44_balanced_v4_docs_train.jsonl.gz
5d9f4d943ba03b55969a2e6929599106ea1b6ab55d07d0513535bf333f8d2094  data/v5_data/v5_cf_train.jsonl
89b7d962e6895dd16b6d13f55a83cc9227b6b97f5105c347face22b4b239c76f  data/v5_data/v5_cf_bank.jsonl.gz
1df78ad39bec9a91b44852113d6bb801c292f16cedf797659cb977fe5d048e8e  data/v44_balanced_v4/multidoc_conflict_sft_v2.jsonl
87573653eb93bd2e949bcaff033367ceb25cc3508d710bdbd66aef117745689e  adapters/c1c_ckpt60/adapter_model.safetensors
69604ff19d292c09c337d9059386c50b0808580ac697bdf5731942a99aaad2c8  data/v44_balanced_v4/v44_balanced_v4_manifest.json
5f49feb46b649763bc8b95620e4faf32c6ec621cf4bf98a5715543fb83f65fba  code_c2a/train_approach2_mongrel_kv_lora.py
29a0a54a8f7c29872b07fdd2088663b96f665cfebb2a8fc8d6e70817b15d2698  code_c2a/cascade3_c2a_s2.py
af3be02649ed8e13111dcade0c323fe5792538b42d90eb9192a6c0d910f30ebd  code_c2a/hybrid_eval_suite_c2a.py
af3be02649ed8e13111dcade0c323fe5792538b42d90eb9192a6c0d910f30ebd  code_c2a/hybrid_eval_suite.py
85c0fe8359265f51e8a7f6d5ddaa29f8a4cbf6dd12a2d3d0cc8fc407d4c9dc66  code_c2a/c2a_suite1_and_chsp_v2_parity.py
9e97367c96e919ac9414cef1fd84957c37fd98d4ec3e878c495c971690bea72d  code_c2a/cascade3_clean_and_c1b.py
SHA
mkdir -p runs
python - "${RECIPE:?Set RECIPE first}" <<'PY'
import argparse, json, os, random, sys, textwrap
from pathlib import Path
from train_approach2_mongrel_kv_lora import (
    build_mongrel_kv_sft_examples, _is_abstention_example,
)
j = json.loads(Path(sys.argv[1]).read_text())
src = Path("code_c2a/cascade3_c2a_s2.py").read_text()
lines = src.splitlines(True)
# Execute only the pinned parser, row classifier, cap and loader call on CPU.
exec("from __future__ import annotations\n" + "".join(lines[128:154]))
exec(textwrap.dedent("".join(lines[268:328])))
ap.allow_abbrev = False
args = ap.parse_args([os.path.expandvars(x) for x in j["commands"]["train"][1:]])
assert not args.nearmiss_prose_qa_jsonl and args.nearmiss_prose_qa_batch_fraction == 0
rng = random.Random(args.seed)
exec(textwrap.dedent("".join(lines[424:433])))
assert (len(examples), sum(map(_row_is_abstain, examples))) == (8351, 507)
exec(textwrap.dedent("".join(lines[433:434])))
docs = [x for x in examples if x["doc_txt"]]
assert (base_tot_n, base_abs_n, len(docs), sum(map(_row_is_abstain, docs))) == (7963, 119, 7915, 71)
assert sum(map(_row_is_abstain, docs[:1440])) == 16

def stage(name, source, edits):
    for old, new in edits.items():
        assert source.count(old) == 1, old
        source = source.replace(old, new)
    compile(source, name, "exec")
    with Path("runs", name).open("x") as out:
        out.write(source)

prefixes = [tuple(pair) for pair in j["prefix_additions"]]
src = "".join(lines[:84]) + "\nCASCADE3_MULTI_TOKEN_REFUSAL_TEMPLATES.extend(" + repr(prefixes) + ")\n" + "".join(lines[84:])
stage("cascade3_c2b_s2.py", src, j["trainer_edits"])
cert = Path("code_c2a/c2a_suite1_and_chsp_v2_parity.py").read_text()
for line in cert.splitlines():
    if line.startswith("sys.path.insert("):
        cert = cert.replace(line, 'sys.path.insert(0, os.environ["PYTHONPATH"])')
    if line.startswith("    ROOT = Path("):
        cert = cert.replace(line, '    ROOT = Path(os.environ["ROOT"])')
pair = "            d_ids, q_ids = runner.paired_ids(doc_txt, q_txt)\n"
assert cert.count(pair) == 1
cert = cert.replace(pair, "").replace("            pkey =", pair + "            pkey =")
stage("c2b_suite1_and_chsp_v2_parity.py", cert, j["cert_edits"])
PY
sha256sum runs/cascade3_c2b_s2.py runs/c2b_suite1_and_chsp_v2_parity.py
```

For seed 6244 the recovered parser and loader yield 7,453 + 480 SFT and 418 CF rows. Of 8,351 rows, 7,844 are answerable. The cap retains floor(7,844 × fraction / (1 − fraction)) abstentions. Empty CF documents yield no document tokens. Their negatives receive no S2 supervision. Preserve the authorization gate and test the boundary separately.

| Cap | Retained / total | Nonempty abstentions / rows | Abstentions in first 1,440 nonempty |
| ---: | ---: | ---: | ---: |
| 0.010 | 79 / 7,923 | 47 / 7,891 | 6 |
| **0.015** | **119 / 7,963** | **71 / 7,915** | **16** |
| 0.020 | 160 / 8,004 | 102 / 7,946 | 19 |
| 0.025 | 201 / 8,045 | 131 / 7,975 | 20 |

The selected prefix includes 15 negative twins, one personal missing case, 53 positive twins and 107 Git, 107 SWE and 102 exact-copy examples. These counts precede tokenizer and packing skips. Verify actual event counts, retained evidence and copy matches at each save. If recall falls below 9/30, reject that save and compare the 0.020 control. Check a stock-prefix control before assigning gains to the patch.

## Training commands

```bash
python -u "$ROOT/runs/cascade3_c2b_s2.py" \
  --model-path "$ROOT/models/cascade3_30b_a3b" \
  --init-adapter "$ROOT/adapters/c1c_ckpt60" \
  --train-data "$ROOT/data/v44_balanced_v4/p4_approach1_sft_v44_balanced_v4_docs_train.jsonl.gz" \
  --cf-train-data "$ROOT/data/v5_data/v5_cf_train.jsonl" \
  --cf-bank-data "$ROOT/data/v5_data/v5_cf_bank.jsonl.gz" \
  --extra-sft-jsonl "$ROOT/data/v44_balanced_v4/multidoc_conflict_sft_v2.jsonl" \
  --extra-sft-upsample 2 \
  --nearmiss-prose-qa-batch-fraction 0 \
  --cf-mix-ratio 0.05 \
  --max-abstain-frac 0.015 \
  --max-doc-tokens 2048 \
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
  --symbol-loss-weight 3.0 \
  --concise-prose-onset-weight 0.0 \
  --concise-prose-direct-eos-weight 0.0 \
  --long-ans-anti-eos-weight 0.0 \
  --long-ans-anti-eos-min-words 9 \
  --base-kl-anchor-weight 0.15 \
  --empty-anchor-base-teacher \
  --plain-anchor-weight 0.20 \
  --plain-anchor-max-new-tokens 192 \
  --seed 6244 \
  --output-dir "$ROOT/runs/cascade3_c2b_v44bal4/train"
```

## Evaluation

Use the staged certification copy. C2A replaces C1D's concatenated primary reference with live-cache split logits. It still deduplicates on a short text prefix plus question, rounds before gating, and can pass seven cases. The edits use distinct truncated document token sequences, exactly eight cases and unrounded comparisons. Its manual top-eight concatenation differs from benchmark u_shape packing. The codec check compares up to 1,024 elements with a Python reference. Require independent Rust byte and decode checks before claiming parity. Compare matched v1 and v2 generations in separate fresh directories if diagnosing a state regression. Never reuse a cached report across adapters.

The bank uses `state`, while the original gate reads `status` with an active fallback. The staged gate requires tenant and eligibility membership and permits eligible superseded A records only for current_a or historical_a. Suite 1 feeds gold documents and directly assigns some refusals, including front-gated adversarial probes. Check actual gate decisions on the same probes and verify memory-off equivalence independently. A completion marker or hardcoded refusal cannot certify either behavior.

The original pipeline evaluates 90, 60, 30 in that order. Use a distinct directory per checkpoint. Run the HF judge against both arms and check the coverage fields directly. The wrapper can warn and still select an incomplete report. Run certification only on the selected candidate. Its label and output directory must match that adapter.

The example selects ckpt90. For the earlier saves set TAG to ckpt60 or ckpt30 and ADAPTER to the corresponding train/checkpoint-60 or train/checkpoint-30 directory.

```bash
TAG=ckpt90
ADAPTER="$ROOT/runs/cascade3_c2b_v44bal4/train/adapter_final"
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
  --output-dir "$ROOT/runs/cascade3_c2b_v44bal4/eval/locked120_${TAG}_chspv2"

MINDFALL_CHSP_V2=1 python -u "$ROOT/code_c2a/hybrid_eval_suite.py" \
  --family cascade3 \
  --benchmark gencap \
  --model-path "$ROOT/models/cascade3_30b_a3b" \
  --adapter-path "$ADAPTER" \
  --arms prompt_text_rag \
  --output-dir "$ROOT/runs/cascade3_c2b_v44bal4/eval/gencap_${TAG}"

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
  --output-dir "$ROOT/runs/cascade3_c2b_v44bal4/eval/lme500_${TAG}_chspv2"

python -u "$ROOT/code_c2a/eval_longmemeval_s.py" \
  --judge-predictions "$ROOT/runs/cascade3_c2b_v44bal4/eval/lme500_${TAG}_chspv2/longmemeval_s_traces.jsonl" \
  --judge-backend hf \
  --judge-model Qwen/Qwen2.5-14B-Instruct \
  --judge-arms prompt_text_rag,chsp_k8v4_l5k4v8 \
  --judge-baseline-arm prompt_text_rag \
  --bf16 \
  --output-dir "$ROOT/runs/cascade3_c2b_v44bal4/eval/judge_${TAG}_qwen14b"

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
  --output-dir "$ROOT/runs/cascade3_c2b_v44bal4/eval/hotpot500_$TAG" \
  --manifest "$ROOT/data/hotpotqa_500.jsonl"

python -u "$ROOT/runs/c2b_suite1_and_chsp_v2_parity.py" \
  --adapter-path "$ADAPTER" \
  --output-dir "$ROOT/runs/cascade3_c2b_v44bal4/eval/cert_suite1_chsp_v2_$TAG" \
  --label "c2b_$TAG"
```

## Promotion gates

Require all checks on one checkpoint. Keep raw reports, predictions, input hashes and adapter identity.

1. LongMemEval-S must have 500 unique questions per arm, 500 valid Wu 2025 judgments and inv=0. Require CHSP ≥247/500, _abs ≥9/30 and FA ≤5% (≤23/470). Report paired changes against text RAG and C2A.
2. Require GenCap ≥36/40 and all 120 canonical u_shape cases with answer F1 ≥0.315 and symbol F1 ≥0.280. Report abstention accuracy and invalid citations.
3. Require 50 matched scenarios × 12 conditions on both same_dist and ood_format. Report v5 and literal v6 separately for memory off, unguarded v1/v2 and front-gated v2. Check current and override ≥90%, strict paired swap ≥85%, memory-off equivalence, zero retire/unauthorized leaks, zero forged citations and zero leaks on both adversarial and forged-header probes (100 each per split). Keep unguarded failures visible and block unrestricted use.
4. Require a passing CHSP v2 verdict on eight distinct Locked documents of at least 512 tokens. Require Rust codec bit equality, M-matched FP versus native split cosine ≥0.99999, zero maximum difference and 8/8 top-1, identical fresh/reused v2 and failed attention-only controls. V2 versus v1 needs minimum cosine ≥0.993, mean ≥0.996 and ≥7/8 top-1. Minimum v2 versus native must reach 0.990.
5. Complete HotpotQA-500 on both arms with identical retrieval. Report F1, EM, contains-gold and retrieval coverage. A comparable C2A run is absent from this archive. Re-evaluate the frozen baseline for a paired comparison. Review regressions before promotion. No separate numeric Hotpot floor was supplied.

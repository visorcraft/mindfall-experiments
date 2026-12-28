# Qwen4 Stage 1 plain-text RAG teacher v2

**CPU verified, untrained.** The [machine recipe](stage1_text_teacher_v44bal4_v2.json) embeds the trainer and the CPU test. The [paired audit](qwen4_s1_v1_forensics.md) explains the interventions. Start fresh from BF16 `Qwen/Qwen4-35B-A3B` revision `c93e56b88723044caa5fb44d752795e41f7a0cc8`. Verify the local snapshot provenance before running. Architecture and EOS checks alone cannot establish the revision.

## Fixed experiment

| Setting | Value |
|---|---|
| Runtime | Batch 10 loader, Transformers 5.27.1, `triton==3.7.1`, require `fla_gdn_enabled=True` and 40 patched expert layers during training. Keep the frozen 41 GB `layers.1.ple.ple_embedding` on CPU. Use non-reentrant checkpointing only on each `layer.mlp`. |
| Prompt | Text-only paired chat, `reasoning_effort="off"`, `enable_thinking=False`, EOS 248046. No incoming adapter, optimizer state, MHSP, quantization or privileged teacher. |
| PEFT | QSA Q/K/V/O at 3, 7, 11, 15, 19, 23, 27, 31, 35, 39. Rank 8, alpha 16, dropout 0, no bias tuning. Freeze all base parameters. Require 80 trainable tensors and 1,720,320 parameters. |
| AdamW | Seed 53, separate auxiliary RNG seed 54. One example at a time, accumulate 16 accepted examples, clip norm 1, decay .01, five warmup steps to 2e-5, cosine to 2e-6 at step 50. Save at 10, 20, 30, 40 and 50. |
| Data | v44_balanced_v4 plus conflict_v2 twice, no counterfactual bank. Post-mix and committed-window `max_abstain_frac=0.015`. Normalize headers and attempt eight blocks on every positive with .85 probability of gold rank zero before U-shape. Keep shorter safe packs. |
| Budgets | 2,048 document tokens and 1,024 query plus answer tokens including EOS. Require cited, bridge and required chunk IDs after packing. Skip unfit examples. Use the frozen-base plain teacher for up to 96 greedy tokens per prompt. |

**Why rank 8 and 50 steps.** The v1 median stable rank fell from 1.70 to 1.34 while the combined update norm more than doubled. Rank 16 and 32 would require 3,440,640 and 6,881,280 parameters at the same targets. There is no measured benefit for either. Retain the observed working width and reduce exposure. Cumulative scheduled LR at the five saves is .000159, .000334, .000457, .000520 and .000546. The last value is 66.4% of v1 at its Wu peak and 49.8% of its full run. This is a conservative hypothesis. A changed loss and schedule mean step 50 will differ from v1.

## Objectives and failure controls

1. **Teach answer content before a detachable citation.** Use the original answer for packing and evidence checks. Move the independent citation header of 5,159 positives to a final line. In 2,009 W21 answers the citation is the subject of a verb such as “states” or “records”. Prepend “Memory ” so the attribution remains grammatical. Keep 426 inline answers and 115 negatives unchanged. Validate ordered citation equality, nonempty content and zero citation-first targets across the entire pool. Re-tokenize the transformed answer before computing copied symbol and fact weights of 3.0. Only answer and EOS predictions enter weighted CE, normalized by the sum of token weights.
2. **Prevent a citation from ending the answer prematurely.** On half the positives, uniformly select a length from one through the number of gold citations and force that many in order after the same prompt. Penalize only EOS at the next position with weight .50. This counterfactual uses retained IDs and a separate uncached pass. Intact answers still receive ordinary EOS supervision. The change targets the 52 bare LME answers at step 100 while permitting valid citations. Track generic filler and unsupported answers as possible substitutions.
3. **Penalize refusal completions on positives.** Use one event per positive, drawn from audit codes 1 through 6 with weights 60/28/7/2/1/2. These cover 130/144 and 118/129 LME flags and 36/47 and 35/43 Locked flags at steps 50 and 100. Exclude contractions with ambiguous “can” tokenization and rare “unable” variants. Verify decoded preamble and suffix boundaries at startup and protect any incomplete pieces before the token completing “cannot”. Feed the neutral lead without labels. Apply .40 times mean token UL over the remaining refusal suffix. The nominal coefficient rises from .1625 to .40 and the event definition changes. No phrase is blocked during inference.
4. **Preserve plain capabilities.** Independently sample the 48 GenCap-disjoint prompts on .75 of rows and weight KL(base ∥ student) by .50. Disable adapters, switch to eval mode, cache frozen BF16 logits on CPU and restore training mode. Mean KL across rollout positions gives expected coefficient .375 versus .1575. The longer horizon covers more final-answer behavior. It cannot correct mistakes shared with the base. Keep GenCap at 192 tokens and inspect the item transitions.
5. **Preserve honest refusals.** Neither UL term runs on negatives. The cap permits at most 12 negatives in 800 accepted rows. Do not force a guess on insufficient evidence. Keep the retriever and benchmark prompts fixed. Compare Git hit refusals with MAB misses and inspect actual retained IDs. Where evidence is absent, investigate retrieval separately before changing supervision.

Each term is divided by 16 once. For context length C and target length k, feed the context plus the first k−1 target tokens. Keep the last k logits starting at C−1. For a bad token with logit b, use softplus(b − logsumexp(other logits)), exactly −log(1−p) without the product or a probability clamp. The derivative on that logit is p/k. A rare individual token can still have a small gradient.

The step log reports step, cumulative accepted and negative counts, cumulative counters, LR, pre-clip norm and seven per-window sums. In order these are weighted CE, mean token UL, joint suffix probability, first scored token probability, forced EOS UL, anchor KL and the norm of the scaled UL logit gradient summed over events. Divide by window counts from counter differences. The first loss is normalized within each example. The other loss sums precede auxiliary weighting. Logit gradients use the actual .40/16 scale. Compare these diagnostics before attributing a future failure to vanishing gradients.

## CPU verification

The documented replay checked the two training digests and complete source histogram. The 7,453 main rows and 480 conflict copies give 7,933 rows. Of 339 negatives it drops 224, leaving 115/7,709 (1.492%). The pool has 36,467 candidate blocks, 2,503 rows with required IDs and 2,399 with fact spans. All four target counts and every row's citation sequence passed. The example cap applies again during optimization.

The embedded test instantiates a random four-layer `Qwen4MoeForCausalLM` with three linear-attention layers, one QSA layer, PLE and eight rank-8 PEFT tensors. It records frozen teacher logits before perturbing the zero-initialized adapter factors. It compares each tail to an independent full sequence slice, checks scalar losses and analytic logit gradients, then differentiates through the adapter parameters. With p the student softmax, y a one-hot label, q the teacher distribution and k the number of scored positions, the references are (p−y)w/Σw for CE, (y−p)pᵧ/((1−pᵧ)k) for UL, and (p−q)/k for KL.

| CPU term | Unscaled loss | Adapter gradient norm | Max absolute logit gradient error |
|---|---:|---:|---:|
| Weighted CE | 5.531483 | .564463 | 1.49e-8 |
| Refusal suffix | .00395309 | .00197637 | 8.15e-10 |
| Plain KL | .000287881 | .00341505 | 6.37e-10 |
| Forced EOS | .00396675 | .00219197 | 1.40e-9 |

The three-token 1% control gave a gradient norm ratio of 3,366.999 for mean token UL versus joint UL. These are synthetic checks using Python 3.12, Torch 2.16.0, Transformers 5.27.1 and PEFT 0.22.0 on CPU. The documented staging block compiled all four scripts and parsed the three suite invocations and judge invocation with abbreviations disabled. The actual trainer accepted the full replay command and rejected `--cpu-repl`. Use ordinary Python with assertions enabled. The CPU probe uses reference kernels and synthetic IDs. It does not load the 35B tokenizer or weights, certify GPU memory, validate FLA numerics or predict benchmark improvements.

## Stage and replay

Run Bash from an empty run parent. Set `RECIPE` to the JSON file, `T` to Mindfall’s train directory at `70fc3fb090145755c9c881dc0f1d63a71aac046c`, `B10` to the full recovered Batch 10 code directory, `V` to v44_balanced_v4 and `MODEL` to the local model snapshot. Use absolute environment values. Use Python 3.12 with Torch, PEFT and Transformers 5.27.1 with Qwen4 support. GPU execution also needs the runtime kernels. Keep the manifest and upstream attribution. Only the two named training inputs enter the mix. Exclude ood288 and all v5 rows, including the bank and both evaluation splits.

```bash
set -euo pipefail
: "${RECIPE:?}" "${T:?}" "${B10:?}" "${V:?}" "${MODEL:?}"
export RECIPE T B10
export PYTHONPATH="$T:$B10${PYTHONPATH:+:$PYTHONPATH}"
RUN="$PWD/qwen4_s1_v2"
export RUN
mkdir "$RUN"
python - <<'PY'
import ast, argparse, hashlib, json, os, runpy
from pathlib import Path
r, t, b, recipe = map(lambda key: Path(os.environ[key]), ("RUN","T","B10","RECIPE"))
c = json.loads(recipe.read_text())
def checked(path, prefix=""):
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest() != c["source_sha256"][prefix + path.name]:
        raise ValueError(path.name)
    return raw.decode()
checked(t / "train_approach2_mongrel_kv_lora.py")
checked(b / "qwen4_mhsp_runtime.py")
checked(t / "train_approach1_lora.py")
checked(t / "approach2_p57_dual_channel.py")
checked(b / "approach2_p57_dual_channel.py", "batch10/")
src = "\n".join(c["trainer_lines"]) + "\n"
if hashlib.sha256(src.encode()).hexdigest() != c["trainer_sha256"]:
    raise ValueError("trainer drift")
(r / "teacher.py").write_text(src)
(r / "stage1_text_teacher_v44bal4_v2.json").write_bytes(recipe.read_bytes())
suite = checked(b / "hybrid_eval_suite.py").replace("argparse.ArgumentParser()", "argparse.ArgumentParser(allow_abbrev=False)")
suite = suite.replace("self.tok = tok", """self.tok = tok
            from functools import partial
            tok.apply_chat_template = partial(tok.apply_chat_template, reasoning_effort="off", enable_thinking=False)""")
suite = suite.replace("enable_qwen4_fast_kernels(base, use_fla=use_fla)", """from importlib.metadata import version
            if version("triton") != "3.7.1" or not enable_qwen4_fast_kernels(base, use_fla=use_fla)["fla_gdn_enabled"]:
                raise RuntimeError("Qwen4 kernel mismatch")""")
suite = suite.replace("return self.tok.decode(gen_ids,", """self.generated_tokens = len(gen_ids)
        return self.tok.decode(gen_ids,""", 1)
suite = suite.replace('arm_res[arm] = {"pred": pred_c,', 'arm_res[arm] = {"generated_tokens": runner.generated_tokens, "hit_limit": runner.generated_tokens == max_new_tokens, "retained_ids": sorted(ret_ids), "pred": pred_c,')
judge = checked(t / "eval_longmemeval_s.py").replace("argparse.ArgumentParser(", "argparse.ArgumentParser(allow_abbrev=False,")
(r / "suite.py").write_text(suite)
(r / "eval_longmemeval_s.py").write_text(judge)
(r / "eval_general_capability.py").write_bytes(checked(t / "eval_general_capability.py").encode())
# Exercise the actual CLI declarations without loading any accelerator libraries.
body = next(n.body for n in ast.parse(suite).body if isinstance(n,ast.FunctionDef) and n.name=="main")
ns = {"argparse": argparse}
for stmt in body:
    if "parse_args(" in ast.unparse(stmt):
        break
    exec(compile(ast.Module([stmt], []), "suite", "exec"), ns)
judge_parser = runpy.run_path(str(r / "eval_longmemeval_s.py"))["build_arg_parser"]()
for parser, cases in [(ns["ap"],c["eval_argv"]), (judge_parser,[c["judge_argv"]])]:
    assert not parser.allow_abbrev
    for argv in cases:
        parser.parse_args(argv)
        print("parsed", argv)
PY
python -m py_compile "$RUN"/*.py
args=(--data "$V" --model-path "$MODEL" --output-dir "$RUN/train")
python "$RUN/teacher.py" "${args[@]}" --cpu-replay
```

## Launch and evaluate

Continue in the same shell on one GPU. Supply `LOCKED` and `TIERED` matching the manifest hashes for `locked_120_chat.jsonl` and `locked_120_rust_tiered_v1.jsonl`, and `RETRIEVER` for P2c. Make the cleaned LongMemEval-S dataset and judge available to the HF loader. Evaluation uses the staged Batch 10 suite with the pinned Mindfall LongMemEval and corrected GenCap scorers and text-only generation.

```bash
python -u "$RUN/teacher.py" "${args[@]}" 2>&1 | tee "$RUN/train.log"
export MODEL LOCKED TIERED RETRIEVER V
PYTHONPATH="$B10" python - <<'PY'
import hashlib, json, os, subprocess, sys
from pathlib import Path
r = Path(os.environ["RUN"])
c = json.loads((r / "stage1_text_teacher_v44bal4_v2.json").read_text())
hashes = json.loads((Path(os.environ["V"]) / "v44_balanced_v4_manifest.json").read_text())["input_sha256"]
for key,name in [("LOCKED","locked_120_chat.jsonl"),("TIERED","locked_120_rust_tiered_v1.jsonl")]:
    if hashlib.sha256(Path(os.environ[key]).read_bytes()).hexdigest() != hashes[name]:
        raise ValueError(key)
for step in range(10, 51, 10):
    paths = dict(os.environ, ADAPTER=r / "train" / f"checkpoint-{step}", EVAL=r / f"eval-{step}")
    paths["EVAL"].mkdir()
    for script, argv in [("suite.py", a) for a in c["eval_argv"]] + [("eval_longmemeval_s.py", c["judge_argv"])]:
        subprocess.run([sys.executable, str(r / script), *(a.format_map(paths) for a in argv)], check=True)
PY
```

## Selection and release criteria

Use exactly the five saves from this single run. Check unique IDs, complete coverage, fixed decoding budgets and all metrics on the **same save**. Require Wu ≥300/500 with zero invalid judgments, FA ≤23/470, judged unanswerables ≥9/30 and GenCap ≥36/40. Report the full item misses and both directions of abstention error. Require Locked 120/120 with zero invalid citations and at least .2067 symbol F1, .1895 answer F1 and .5667 abstention accuracy, retaining the Q1B text floors. Report v1 step 50 alongside any candidate so small regressions remain visible.

Add a zero-bare gate on both retrieval suites. Count raw and normalized strings fully matching `(?:\[mem:\d+\]\s*)+` after stripping. Reject any such answer or empty output. Review the union of bare and FA cases, citation-first continuations, generation-limit hits, retained coverage, evidence support and false answers after refusals clear. The staged evaluator records generated length, limit hits and retained IDs on the Qwen4 retrieval traces. A limit hit alone does not establish that a sentence is incomplete.

Prefer the most Wu correct, then fewest FA, then earliest passing step. Withhold promotion if none passes. Preserve the run manifest, adapter, kernel and loss logs, traces and reports. Treat these evaluations as development comparisons because their aggregates informed the recipe. Confirm on untouched data before release. Keep every held-out example, ID, trace and judgment out of training and distillation.

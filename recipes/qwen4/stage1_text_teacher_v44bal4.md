# Qwen4 Stage-1 Plain-Text RAG Teacher v1

[Machine recipe](stage1_text_teacher_v44bal4.json) · [Forensic audit](qwen4_fa_forensics.md)

**CPU replay verified, untrained.** One fresh BF16 adapter for `Qwen/Qwen4-35B-A3B`. All benchmark thresholds below are prospective.

## Why this run

Q1D-A step 10 scored 289/500 with 26/30 judged unanswerables and 135/470 false abstentions (28.72%). Only MHSP was logged. Q1D-B reached 276/500 with 147 flags. Q1B step 50 reached 287/499 valid MHSP judgments (one invalid) and 277/500 on text, with 135 and 136 flags. The text arm carries the same problem. Start from stock weights and saved answers. Never initialize from Q1B or distill its refusals.

The dominant opening is `I cannot determine` (75 A, 79 Q1B MHSP, 79 Q1B text). Other exact openings are `Based on the provided context, I cannot determine`, `Based on the context provided, I cannot determine`, `Based on the available context, I cannot determine`, `Based on the context, I cannot determine`, `I'm sorry, but I cannot determine`, `I can't determine` and `I'm unable to determine`. Together these cover 118/135, 124/135 and 126/136 flags. Hundreds of unflagged answers begin with `Based on`. Condition on the neutral lead-in and penalize the joint probability of just the refusal suffix, including its leading space. Leave partial answers and late caveats alone.

Q1B GenCap was 35/40, or 36/40 after accepting Markdown around the correct HAVING answer. A stayed at 34/40. Both missed the unfinished powers calculation, forbidden-letter greeting and two-line instruction. A recovered tree lookup complexity but lost a modulo final answer, a combinations problem and exact word count. Preserve plain behavior with frozen-base KL on 48 disjoint prompts. The differences do not establish a training cause.

## Fixed run

Use the pinned model snapshot in the JSON, EOS 248046, `enable_thinking=False`, `reasoning_effort="off"`. The Batch 10 runtime loads BF16 with the frozen 41 GB `layers.1.ple.ple_embedding` on CPU. Checkpoint only `layer.mlp` non-reentrantly. Transformers 5.27 decoder-layer checkpointing can null the cache. Use PEFT rank 8, alpha 16, dropout zero, no bias, QSA Q/K/V/O only at layers 3, 7, 11, 15, 19, 23, 27, 31, 35, 39. Audit 80 tensors and 1,720,320 parameters. Freeze experts, router, indexer, GDN, PLE and all base weights.

The new entry point replaces the Q1B/Q1C/Q1D student loop. It follows the Batch 10 clean text branch and reuses the actual runtime and shared loader. Concatenate the paired chat IDs before a single causal answer pass. No MHSP snapshots, split state, quantization, VJP replay, teacher adapter or privileged KL. Only saved answer tokens and EOS receive CE. Weight verified copied symbols and fact spans 3.0. Pack complete evidence under 2,048 document tokens, prioritize cited, bridge and required chunk IDs, then recheck after padding and U-shape ordering. Attempt eight blocks on every positive with 0.85 gold-first probability. Keep shorter packs when safe distractors do not fit. Skip overlong QA above 1,024 without clipping.

Use seed 53, 100 AdamW updates of 16 accepted examples, five warmup steps, peak 2e-5, cosine to 10%, weight decay 0.01 and clipping 1.0. Save every 25. These are proposed settings. On positives sample one refusal event with probability 0.65, weighted by observed counts, and add 0.25 times negative log of one minus the conditional suffix probability. Independently sample plain-anchor KL with probability 0.45 and weight 0.35. Cache up to 48 greedy tokens per prompt with adapters disabled. Use a separate no-memory chat matching GenCap. No benchmark prompts enter the anchor pool.

## Stage and replay

Run Bash from an empty run parent. Set `RECIPE` to the JSON file, `T` to Mindfall’s train directory at `70fc3fb090145755c9c881dc0f1d63a71aac046c`, `B10` to the full recovered Batch 10 code directory, `V` to v44_balanced_v4 and `MODEL` to the local model snapshot. Use absolute environment values. Use Python 3.12 with Torch and the training dependencies. GPU execution also needs Transformers 5.27.1 with Qwen4 support, PEFT and the runtime kernels. Keep the manifest and upstream attribution. Only the two named training inputs enter the mix. Exclude ood288 and all v5 rows, including the bank and both evaluation splits.

```bash
set -euo pipefail
: "${RECIPE:?}" "${T:?}" "${B10:?}" "${V:?}" "${MODEL:?}"
export RECIPE T B10
RUN="$PWD/qwen4_s1_v1"
export RUN
mkdir "$RUN"
python - <<'PY'
import ast, argparse, hashlib, json, os, runpy
from pathlib import Path
r, t, b, recipe = map(lambda key: Path(os.environ[key]), ("RUN","T","B10","RECIPE"))
c = json.loads(recipe.read_text())
def checked(path):
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest() != c["source_sha256"][path.name]:
        raise ValueError(path.name)
    return raw.decode()
checked(t / "train_approach2_mongrel_kv_lora.py")
checked(b / "qwen4_mhsp_runtime.py")
src = "\n".join(c["trainer_lines"]) + "\n"
if hashlib.sha256(src.encode()).hexdigest() != c["trainer_sha256"]:
    raise ValueError("trainer drift")
(r / "teacher.py").write_text(src)
(r / "stage1_text_teacher_v44bal4.json").write_bytes(recipe.read_bytes())
suite = checked(b / "hybrid_eval_suite.py").replace("argparse.ArgumentParser()", "argparse.ArgumentParser(allow_abbrev=False)")
suite = suite.replace("self.tok = tok", """self.tok = tok
            from functools import partial
            tok.apply_chat_template = partial(tok.apply_chat_template, reasoning_effort="off", enable_thinking=False)""")
judge = checked(t / "eval_longmemeval_s.py").replace("argparse.ArgumentParser(", "argparse.ArgumentParser(allow_abbrev=False,")
(r / "suite.py").write_text(suite)
(r / "eval_longmemeval_s.py").write_text(judge)
(r / "eval_general_capability.py").write_bytes((t / "eval_general_capability.py").read_bytes())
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
PY
python -m py_compile "$RUN"/*.py
export PYTHONPATH="$T:$B10"
args=(--data "$V" --model-path "$MODEL" --output-dir "$RUN/train")
python "$RUN/teacher.py" "${args[@]}" --cpu-replay
```

CPU replay checks SHA-256, the actual post-mix cap and the entire source histogram. The 7,453 SFT rows plus 240 conflicts twice give 7,933 rows with 339 abstentions. Drop 224 to retain 115/7,709 (1.492%), including 104 negative twins and 11 personal-missing rows. All 299 positive twins remain. There are 531 Git, 608 SWE and 540 exact-copy rows (1,679 total), 160 each of the three conflict types, 2,503 rows with required IDs, 2,399 with fact spans and 36,467 candidate blocks. The separate cumulative cap permits at most 24 abstentions in 1,600 accepted examples. It guarantees no minimum. CPU replay does not establish Qwen4 token fit, GPU memory or training scores.

## Launch and evaluate

Continue in the same shell on one GPU. Supply `LOCKED` and `TIERED` matching the manifest hashes for `locked_120_chat.jsonl` and `locked_120_rust_tiered_v1.jsonl`, and `RETRIEVER` for P2c. Make the cleaned LongMemEval-S dataset and judge available to the HF loader. Evaluation uses the staged Batch 10 suite with the pinned Mindfall LongMemEval and corrected GenCap scorers and text-only generation.

```bash
python -u "$RUN/teacher.py" "${args[@]}" 2>&1 | tee "$RUN/train.log"
export MODEL LOCKED TIERED RETRIEVER V
PYTHONPATH="$B10" python - <<'PY'
import hashlib, json, os, subprocess, sys
from pathlib import Path
r = Path(os.environ["RUN"])
c = json.loads((r / "stage1_text_teacher_v44bal4.json").read_text())
hashes = json.loads((Path(os.environ["V"]) / "v44_balanced_v4_manifest.json").read_text())["input_sha256"]
for key,name in [("LOCKED","locked_120_chat.jsonl"),("TIERED","locked_120_rust_tiered_v1.jsonl")]:
    if hashlib.sha256(Path(os.environ[key]).read_bytes()).hexdigest() != hashes[name]:
        raise ValueError(key)
for step in (25,50,75,100):
    paths = dict(os.environ, ADAPTER=r / "train" / f"checkpoint-{step}", EVAL=r / f"eval-{step}")
    paths["EVAL"].mkdir()
    for script, argv in [("suite.py", a) for a in c["eval_argv"]] + [("eval_longmemeval_s.py", c["judge_argv"])]:
        subprocess.run([sys.executable, str(r / script), *(a.format_map(paths) for a in argv)], check=True)
PY
```

## Promotion

Require 500 unique judgments, zero invalid, Wu 2025 ≥300/500, FA ≤23/470 (≤5%), judged _abs ≥9/30 and corrected GenCap ≥36/40. Report per-item misses, domain scores, truncation and both abstention directions. For Locked-120 require all 120 and zero invalid citations. Proposed non-regression floors use Q1B **text** scores of 0.2067 symbol F1, 0.1895 answer F1 and 0.5667 abstention accuracy. Compare unrounded values where available. Apply all gates to one checkpoint. Among passing saves choose most Wu correct, then lowest FA, then earliest step. If none pass, withhold promotion. Preserve adapter, revision, manifest, logs, traces and reports. Freeze the selected text adapter for later MHSP v2 student supervision on authorized training examples only. Keep held-out inputs and predictions out of distillation.

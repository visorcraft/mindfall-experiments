# Cascade 3 Stage-1 plain-text RAG teacher v2

**CPU verified, untrained.** Use the [machine recipe](stage1_text_teacher_v44bal4_v2.json) for one continuous run. The [v1 audit](cascade3_s1_v1_forensics.md) explains the targets. Start from the original unrotated BF16 `nvidia/Nemotron-Labs-Cascade-3-30B-A3B` with a fresh adapter and optimizer. Use the fast tokenizer, thinking disabled and native EOS 11. Run only the text arm. No prior adapter, rotation, quantization, recurrent-state injection or document gradient replay.

## Fixed run

| Setting | Choice |
|---|---|
| Attention | Q/K/V/O at 5, 12, 19, 26, 33, 42. Rank 32, alpha 64, peak LR 3e-5. |
| Mamba-2 | Only 23 `in_proj` modules. Rank 16, alpha 32, peak LR 1.2e-5. |
| Optimizer | AdamW, decay .01, norm clip 1, no dropout or bias tuning. Freeze everything outside the 47 adapters. |
| Schedule | Seed 6244, microbatch one, accumulate 16 accepted rows. Warm up 18 steps then cosine to 10% at 180. Save every 45. |
| Context | 2,048 document and 768 QA tokens. Normalize memory headers. Use U-shape with probability .90, pad eligible examples toward eight blocks with probability .80 and rank-zero gold probability .80. |
| Supervision | Saved answer and EOS with prompt masked and symbol weight 3.0. Full document, question and answer in one causal forward. Use the canonical abstention only on negatives. |
| Auxiliary losses | Bare-cite EOS .50, positive and negative Brier .25, post-citation relative weight .35, negative token-2 margin .30. Concise and long-answer auxiliary weights zero. |
| Anchors | Require `--empty-anchor-base-teacher`. Empty-context KL .20 on eligible positives and plain KL .30 on all rows, independent .50 draws. Keep the 48 frozen-base plain prompts and 192-token generation cap. |

**Why this scale.** Quadrupling both ranks retains alpha/r = 2. The archived tensor shapes give 6 × 32 × (2 × 6,784 + 2 × 2,944) = 3,735,552 attention parameters and 23 × 16 × (2,688 + 10,304) = 4,781,056 recurrent parameters. Total 8,516,608, about .0284% of nominal 30B. At 16 bytes per trainable weight for FP32 parameters, gradients and two moments, persistent adapter state is about 130 MiB, up 97.46 MiB. V1 peak allocated was 62.54 GiB against the supplied 143.8 GiB capacity, a nominal 81.26 GiB gap. That excludes allocator reserves, other processes and changing activation or workspace peaks. Measure on the H200.

The 3× peaks and doubled horizon give cumulative attention LR .001078, .002153, .002738 and .002945 at the saves, about 6× v1 by the end. Mamba receives 40% of each value. The suggested 5e-5/2e-5 would approach 10× v1. With GenCap already below gate at two saves, use the smaller increase and stronger independent anchors. Expected plain coefficient per row rises from .070 to .150 and empty coefficient per eligible row from .0525 to .100. These choices are hypotheses. Compare all saves under identical decoding.

## Refusal policy

Keep the gold-excluding onset and post-citation UL at .40. On each accepted positive, backpropagate the main loss, then do one separate uncached document + question + forced-prefix pass at **.60**. Divide each by 16. The additional pass averages only suffix positions. For a protected preamble of length m, the first scored logit is m−1 within the retained prefix logits. Decode both sides and abort on a boundary mismatch. The JSON records every protected preamble and scored suffix. The dominant suffix is ` cannot determine` after `Based on the provided context, I`. Neither the neutral preamble nor generic affirmative “I can” is an opening target in this pass.

Use a capped frequency allocation. Every fourth eligible row starting at zero gets the dominant template. Cycle the other 22 in order across remaining slots. In 88 events this yields 22 dominant and three per other template. At the projected 2,846 positives this gives 712 dominant events versus 84 in v1. Its average coefficient per positive rises from .40/17 to .60/4, 6.375× before suffix averaging. Raw proportional sampling would concentrate roughly 60% on one opening. V1 already spent 47.5% of logged loss on prefix UL, so avoid .80 or increasing both terms together. Keep the onset and prefix counters separate.

The six additions are generic refusal phrases observed in the two suites. No evaluation questions, IDs, labels, examples or retrieved evidence enter training. Since error analysis informed the recipe, treat repeat scores as development comparisons and confirm generalization on untouched data. At each save count raw flags, matched openings, delayed denials, non-refusal errors and true abstentions. Inspect Git and SWE zero-symbol rates independently. Reaching ≤5% needs more than phrase substitution.

## CPU replay

The pinned main file contributes 7,453 examples, the 240 conflict rows appear twice, and the v5 loader adds 418 counterfactuals at .05. The .015 cap reduces 507 negatives to 119. Removing 48 empty documents leaves 7,915 candidates with 71 negatives. Counts below precede tokenizer and packing skips. Check accepted counts against training history.

| Step | Candidates | Negative | Git | SWE | Exact copy | Negative twin | Positive twin | Personal missing | Required IDs | Fact spans |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 45 | 720 | 11 | 51 | 53 | 47 | 11 | 30 | 0 | 224 | 213 |
| 90 | 1440 | 16 | 107 | 107 | 102 | 15 | 53 | 1 | 423 | 408 |
| 135 | 2160 | 26 | 148 | 161 | 161 | 23 | 67 | 3 | 648 | 625 |
| 180 | 2880 | 34 | 197 | 227 | 214 | 30 | 98 | 4 | 868 | 838 |


## Stage and validate

Use a fresh worker root containing the companion JSON. Put Mindfall revision `70fc3fb090145755c9c881dc0f1d63a71aac046c` under `mindfall`. Provide the three pinned recovered files under `code_c2a` and the data at the relative names in `sha256`. Keep assertions enabled. The replay used Python 3.12, PyTorch 2.16.0 CPU, Transformers 5.27.1 and PEFT 0.22.0. Use a CUDA BF16 build for training.

The patch applies one-based inclusive ranges in reverse to the original C2A source. The staged SHA-256 is `6fb0a2279371b95e3baed5041a2a0cf2f4826839f6fdd668c19ad0216ee0bf40`. This block compiles the trainer, verifies hashes and sampling, strictly parses all 17 invocations and checks causal loss alignment, gold exclusion and document gradients. Character tokenization tests the boundary logic only. Native tokenization and GPU execution remain worker checks. Run all blocks in the same shell.

```bash
set -euo pipefail
export RECIPE="$PWD/stage1_text_teacher_v44bal4_v2.json"
export PYTHONPATH="$PWD/mindfall/train:$PWD/code_c2a"
python - <<'PY'
import argparse, hashlib, json, os, py_compile, random, sys, textwrap
from pathlib import Path
from collections import Counter
from string import Template

assert __debug__
j = json.loads(Path(os.environ["RECIPE"]).read_text())
for path, digest in j["sha256"].items():
    assert hashlib.sha256(Path(path).read_bytes()).hexdigest() == digest, path

lines = Path("code_c2a/cascade3_c2a_s2.py").read_text().splitlines(True)
for first, last, new in reversed(j["replace_inclusive_lines"]):
    lines[first-1:last] = [s + "\n" for s in new]
src = "".join(lines)
assert hashlib.sha256(src.encode()).hexdigest() == j["staged_sha256"]
assert not any(x in src for x in ("init_adapter", "snapshot", "stage_for_qa_pass", "quantize_", "replay_doc_state_vjp"))
cmd = j["commands"]
trainer = Path(cmd["train"][0])
trainer.parent.mkdir(parents=True, exist_ok=True)
if trainer.exists():
    assert trainer.read_text() == src
else:
    with trainer.open("x") as f:
        f.write(src)
py_compile.compile(str(trainer), doraise=True)
sys.path.insert(0, str(trainer.parent))
import cascade3_s1 as s
import hybrid_eval_suite_c2a
from eval_longmemeval_s import build_arg_parser
a = s.parse_args(cmd["train"][1:])
raw = s.load_rows(a)
cap, n_abs, n = s._cap_abstain_pool(raw, a.max_abstain_frac, random.Random(a.seed))
docs = [x for x in cap if x["doc_txt"]]
r = j["cpu_replay"]
assert sum(x["source"].startswith("cf:") for x in raw) == r["cf"]
assert len(raw) == r["main"] + r["conflicts"]*r["repeat"] + r["cf"]
for label, rows, expected in zip(r["order"], [raw, cap, docs, *[docs[:16*int(i)] for i in j["checkpoints"]]], r["counts"], strict=True):
    counts = Counter(x["source"] for x in rows)
    got = [len(rows), sum(map(s._row_is_abstain, rows))]
    got += [counts[k] for k in r["columns"][2:8]]
    got += [sum(bool(x.get(k)) for x in rows) for k in r["columns"][8:]]
    assert got == expected, (label, got)
    print(label, got)
assert len(s.CASCADE3_MULTI_TOKEN_REFUSAL_TEMPLATES) == 23
assert len(s.BUILTIN_PLAIN_ANCHOR_PROMPTS) == 48
def ids(path):
    rows = [json.loads(l) for l in Path(path).read_text().splitlines() if l.strip()]
    assert len(rows) == 120
    return {str(x.get("query_id") or x.get("id")) for x in rows}
locked = ids("data/locked_120_chat.jsonl")
assert len(locked) == 120 and "1363" in locked and locked == ids("data/locked_120_rust_tiered_v1.jsonl")

ev = Path(cmd["locked120"][0]).read_text()
exec(textwrap.dedent(ev[ev.index("    ap = argparse.ArgumentParser()"):ev.index("    args = ap.parse_args()")]))
judge = build_arg_parser()
ap.allow_abbrev = judge.allow_abbrev = False
plan = [cmd["train"]]
for step, name in j["checkpoints"].items():
    for key in ("locked120", "gencap", "lme500", "judge"):
        argv = [Template(x).substitute(TAG="ckpt"+step, ADAPTER=str(Path(a.output_dir)/name)) for x in cmd[key]]
        opts = (judge if key == "judge" else ap).parse_args(argv[1:])
        assert (opts.judge_arms if key == "judge" else opts.arms) == "prompt_text_rag"
        plan.append(argv)
assert len(plan) == 17
(trainer.parent/"plan.json").write_text(json.dumps(plan, indent=2))
print("Strict parsing passed for all 17 invocations", j["staged_sha256"])

# Exercise the staged loss and prefix indexing on a tiny causal CPU model.
import torch
import torch.nn.functional as F
from types import SimpleNamespace
from cascade3_s1 import _combined_event_unlikelihood_from_logits_1d
torch.manual_seed(6244)
class Probe(torch.nn.Module):
    def __init__(self):
        super().__init__()
        self.emb = torch.nn.Embedding(32, 8)
        self.head = torch.nn.Linear(8, 32)
    def forward(self, input_ids, use_cache, logits_to_keep):
        assert not use_cache and input_ids[0,:2].tolist() == [1,2]
        h = self.emb(input_ids).cumsum(1)
        return SimpleNamespace(logits=self.head(h[:, -logits_to_keep:]))
peft_model = Probe()
d_ids, q_ids, qa_ids = [1,2], [3,4], [3,4,5,11]
full_rag_t = torch.tensor([d_ids+qa_ids])
labels_t, weights_t = torch.tensor([[-100,-100,5,11]]), torch.tensor([[1.,1.,3.,1.]])
exec(textwrap.dedent(src[src.index("            s_logits = peft_model(input_ids=full_rag_t"):src.index("            # 1) Anti-bare")]))
ref = peft_model(full_rag_t, False, 6).logits[0,3:5]
assert torch.allclose(loss, (F.cross_entropy(ref, torch.tensor([5,11]), reduction="none")*torch.tensor([3.,1.])).sum()/4)
ce_norm = torch.autograd.grad(loss, peft_model.emb.weight, retain_graph=True)[0][1].norm()
rul, _, _ = s.hv.compute_hybrid_anti_refusal_ul_loss(s_logits, len(q_ids), refusal_token_ids=[5,6,7], gold_first_token_id=5, torch_mod=torch)
assert torch.allclose(rul, _combined_event_unlikelihood_from_logits_1d(ref[0], [6,7], torch))
onset_norm = torch.autograd.grad(0.40*rul, peft_model.emb.weight, retain_graph=True)[0][1].norm()
assert onset_norm > 0
loss.backward()
assert peft_model.emb.weight.grad[1].norm() > 0
peft_model.zero_grad()
access_refusal_entries = [([6,7,8,9],1,"probe")] * 23
prefix_index = s.prefix_index
args, device, grad_accum, is_abs = a, "cpu", 16, False
tot_counts, step_c, step_pul, step_loss = Counter(), Counter(), 0., 0.
exec(textwrap.dedent(src[src.index("            if not is_abs and access_refusal_entries:"):src.index("            # 8) True Empty")]))
assert step_c["prefix_ul"] == 1 and peft_model.emb.weight.grad[1].norm() > 0
print("Full-context CE and refusal gradients reached the document")
assert Counter(prefix_index(i) for i in range(88)) == Counter({i:22 if i==4 else 3 for i in range(23)})
assert a.max_steps==180 and a.save_steps==45 and a.grad_accum_steps==16
assert [(p+y,y) for p,y in s.CASCADE3_MULTI_TOKEN_REFUSAL_TEMPLATES]==[(e['full'],e['penalized']) for e in j['refusal_prefixes']]
assert "argparse.ArgumentParser(allow_abbrev=False)" in src
z = peft_model(torch.tensor([[1,2,3,4,6,7,8]]), False, 7).logits[0]
expected = -torch.log1p(-z.softmax(-1)[[5,6],[8,9]]).mean()
assert abs(step_loss - 0.60*expected.item()) < 1e-6
grad = torch.autograd.grad(0.60*expected, peft_model.emb.weight)[0]
assert torch.allclose(grad, peft_model.emb.weight.grad*grad_accum, atol=1e-7)
print("Document gradient norms for CE, onset and prefix", *map(float,(ce_norm,onset_norm,grad[1].norm())))
class CharTokenizer:
    def encode(self, text, add_special_tokens):
        return list(map(ord,text))
    def decode(self, ids):
        return "".join(map(chr,ids))
for (ids,k,label), item in zip(s.build_cascade3_refusal_prefix_entries(CharTokenizer()), j["refusal_prefixes"], strict=True):
    assert label == item["full"] and CharTokenizer().decode(ids[k+1:]) == item["penalized"]
PY
```

## Train and evaluate on the worker

Place the complete original model and tokenizer under `models/cascade3_30b_a3b` and the frozen W21 retriever under `ckpts/p2_retriever`. Record immutable model, tokenizer, retriever, judge and dataset revisions with the run. Cache the cleaned LongMemEval-S dataset and HF judge. Confirm chat rendering with thinking disabled, EOS 11, all 23 decoded boundaries and the expected adapter inventory. Check the first update and longest packs for finite gradients, active checkpointing and peak allocated and reserved memory. Stop on mismatch or OOM. Reject stale outputs.

The plan trains once and runs `hybrid_eval_suite_c2a.py` for every save on `prompt_text_rag` only. Steps 45, 90 and 135 use `checkpoint-45`, `checkpoint-90` and `checkpoint-135`. Step 180 uses `adapter_final`. GenCap uses 40 plain prompts with the C2A 128-token decode limit. Locked-120 uses the canonical contiguous Rust tiered v1 manifest, top eight, u_shape, 2,048 document tokens and 256 new tokens. LongMemEval-S uses dense plus BM25 RRF, top eight, u_shape, 2,048 document tokens and 128 new tokens. Judge each trace with the official Wu et al. (ICLR 2025) category prompts via `--judge-backend hf --judge-model Qwen/Qwen2.5-14B-Instruct --bf16`. The HF model supplies the verdicts.

```bash
python - <<'PY'
import json, os, subprocess, sys
from pathlib import Path
j = json.loads(Path(os.environ["RECIPE"]).read_text())
root = Path(j["run"])
plan = json.loads((root/"plan.json").read_text())
assert __debug__ and len(plan) == 17
assert not (root/"train").exists() and not (root/"eval").exists()
for argv in plan:
    subprocess.run([sys.executable, "-u", *argv], check=True)
PY
```

## Promotion

Require all gates on the same save. Require **at least 255/500 Wu (51.0%), 500 valid judgments, zero invalid, at least 9/30 judged _abs, at most 23/470 raw FA (≤5.0%) and at least 37/40 GenCap**. Judge credit and the raw detector can overlap. For strong Locked-120 use C2B's answer F1 ≥0.315 and exact-symbol F1 ≥0.280, plus abstention accuracy ≥0.950 and zero invalid citations. Use unrounded trace means over defined values. Inspect domain breakdowns, evidence coverage, truncation, copy precision and late refusals. Require all canonical IDs, unique traces and matching adapter provenance. An invalid judgment disqualifies that save. Keep the original verdict and audit any rejudge separately.

```bash
python - <<'PY'
import json, os
from pathlib import Path
from statistics import mean

assert __debug__
j = json.loads(Path(os.environ["RECIPE"]).read_text())
root = Path(j["run"])
arm, g = j["arm"], j["promotion"]
def read(p):
    return json.loads(p.read_text())
def index(p, key):
    rows = [json.loads(l) for l in p.read_text().splitlines() if l.strip()]
    by_id = {str(x[key]): x for x in rows}
    assert len(by_id) == len(rows)
    return by_id

locked = index(Path("data/locked_120_chat.jsonl"), "query_id")
passed = []
for step, name in j["checkpoints"].items():
    tag = "ckpt"+step
    e = root/"eval"
    d = e/f"judge_{tag}_qwen14b"
    rep = read(d/"longmemeval_judge_report.json")["arms"][arm]
    raw = index(e/f"lme500_{tag}"/"longmemeval_s_traces.jsonl", "question_id")
    judged = index(d/"longmemeval_judge_traces.jsonl", "question_id")
    assert raw.keys() == judged.keys() and len(raw) == rep["n"] == g["valid"]
    if rep["n_valid_judgments"] != g["valid"] or rep["judge_invalid_count"] != g["invalid"]:
        print(tag, "incomplete judgments, ineligible")
        continue
    wu = abst = fa = 0
    for q, row in judged.items():
        orig, result = raw[q]["arms"][arm], row["arms"][arm]
        assert all(orig[k] == result[k] for k in ("pred","raw_pred"))
        assert row["is_abstention"] == raw[q]["is_abstention"] == q.endswith("_abs")
        y = result["score"]["judge_correct"]
        assert y in (0, 1)
        wu += int(y)
        if q.endswith("_abs"):
            abst += int(y)
        else:
            flag = orig["score"]["false_abstain"]
            assert flag in (0, 1)
            fa += int(flag)
    assert sum(q.endswith("_abs") for q in raw) == g["abs_total"] == len(raw)-g["answerable"]
    gc = read(e/f"gencap_{tag}"/"general_capability_results.json")
    assert gc["total"] == g["gencap_total"] == len({x["id"] for x in gc["per_item"]}) == len(gc["per_item"])
    assert gc["passed"] == sum(x["passed"] for x in gc["per_item"])
    cases = index(e/f"locked120_{tag}"/"locked120_traces.jsonl", "query_id")
    assert cases.keys() == locked.keys() and len(cases) == g["locked_total"]
    scores = [x["arms"][arm]["score"] for x in cases.values()]
    def avg(k):
        return mean(x[k] for x in scores if x[k] is not None)
    ans, sym, acc = map(avg, ("ans_f1","sym_f1","abstain_correct"))
    invalid = sum(x["invalid_citation"] for x in scores)
    ok = (wu >= g["wu_min"] and abst >= g["abs_min"] and fa <= g["fa_max"]
          and gc["passed"] >= g["gencap_min"] and ans >= g["answer_f1_min"]
          and sym >= g["symbol_f1_min"] and acc >= g["abstention_accuracy_min"]
          and invalid <= g["invalid_citations_max"])
    print(tag, wu, abst, fa, gc["passed"], ans, sym, acc, invalid, ok)
    if ok:
        passed.append((wu, -fa, ans, sym, -int(step), name))
print("Eligible teacher", root/"train"/max(passed)[-1] if passed else "NONE")
PY
```

Rank passing saves by Wu, fewer FA, answer F1, symbol F1 and then earlier step. If none pass, promote nothing. Archive the selected adapter, base revision, prompt contract, hashes, staged source, plan, training history, raw predictions and judge reports together. Freeze that pair for subsequent CHSP v2 student distillation. Stage-1 provides no student parity or authorization certification.

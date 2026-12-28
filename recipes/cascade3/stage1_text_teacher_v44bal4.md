# Cascade 3 Stage-1 Plain-Text RAG Teacher v1

**CPU replay verified. Untrained.** [Machine recipe](stage1_text_teacher_v44bal4.json) contains the exact commands, input hashes, staging edits and gates for one continuous run. Start with the original unrotated BF16 `nvidia/Nemotron-Labs-Cascade-3-30B-A3B`, a fresh LoRA and a fresh optimizer. Use the native fast tokenizer, `enable_thinking=False`, no reasoning-effort argument and EOS 11. Never load C1C, C2A or a teacher adapter.

## Why this trainer

Bolt v3 demonstrated the saved-answer, full-text teacher design at 260/500, 20/30 judged abstentions and 37/40 GenCap. Those are reference results for Bolt. Cascade C2A inherited a reported 48.5% FA prior from C1C step 60. At step 90 its **text** arm scored 245/500, 23/30, 78/470 FA and 38/40. The paired CHSP arm scored 236/500 and flagged 72/470. Initialization was never isolated. Starting clean removes the inherited adapter as a possible source of refusal bias.

`train_approach1_lora.py --family-preset cascade-3-30b-a3b` requires a family contract and defaults to attention-only targets. It lacks C2A's complete padded document and pivoted refusal training loop. Use the recovered `cascade3_c2a_s2.py` with the pinned edits below. Setting its KV noise probability to zero alone still captures state, restores it for QA and replays document gradients. The staged program removes that path, adapter loading and all three task KL paths. Shared hybrid helpers supply losses, architecture checks and activation checkpointing only.

* Every main example uses one differentiable `full_text_rag` forward over document + question + saved answer + EOS. The train and eval prompt builders share `build_paired_chat_token_ids`. The split is only a token boundary. Keeping the last QA-length logits preserves the causal shift, masks the prompt and avoids document vocabulary logits. Abstentions use C2A's canonical sentence. No KV or SSM quantization, split cache, VJP replay, rotation or generated task labels.
* On answerable rows, backpropagate the main loss before a separate uncached full-text refusal pass. Its last `len(pref_ids)-1` logits predict prefix tokens 1 onward. Start at `ul_k+1` and accumulate both gradients before stepping. This avoids holding two full activation graphs. Ordinary autoregressive caching is confined to anchor generation and evaluation.
* Keep the recovered C1B fresh initialization and C2A topology. Train Q/K/V/O at layers 5, 12, 19, 26, 33 and 42 with rank 8, alpha 16. Train only `in_proj` in 23 Mamba-2 blocks with rank 4, alpha 8. Zero dropout and no bias preserve the original scaling and deterministic targets. Expect 47 modules and 2,129,152 trainable parameters. Freeze all base weights including experts, router, conv1d, out_proj, A_log and dt_bias.
* Rank 8/4 has direct Cascade precedent and limits capacity on a short sample. Rank 16/8 doubles adapter parameters and 32/8 increases them further without a matched gain. Rank savings alone cannot guarantee fit on a 141 GB H200. Full-context activations, MoE routing and scan workspaces dominate the uncertainty. Keep MoE and scan checkpointing, microbatch one and 16 valid examples per update.

## Fixed training policy

| Setting | Reason |
|---|---|
| Seed 6244, 90 updates, saves every 30 | Reproduce the C2B exposure budget and inspect early drift at 480, 960 and 1,440 accepted rows. Use one optimizer schedule with no adapter-only restart. |
| AdamW 1e-5 attention, 4e-6 Mamba, 9-step linear warmup, cosine to 10% | Keep Cascade's conservative peak rates while moving recurrent projections more slowly. Warm up fresh low-rank factors. Decay 0.01 and norm clip 1.0 constrain outliers. |
| 2,048 document tokens, 768 QA including EOS | Match evaluation evidence capacity and bound answer memory. C2A permits 128 additional document-side chat framing tokens. Skip oversize or incomplete packs. |
| Normalized headers, required system prompt, padding target 8 with probability 0.80, gold rank zero probability 0.80, post-pack u_shape probability 0.90 | Approximate top-eight retrieval with train-only distractors while retaining some natural lengths and positions. Padding is conditional on fit and excludes CF and abstentions. Prioritize cited, bridge and required chunk IDs. Recheck complete blocks after padding and ordering. |
| Copy weight 3.0, bare-citation EOS penalty 0.50 | Repair weak Git/SWE copying and discourage citation-only replies. Weight symbols and verified fact spans shared by evidence and answer, excluding citation IDs. |
| Long-answer anti-EOS 0, both concise losses 0 | C2A Locked outputs already ran long. The concise source filters miss this mix. |
| Abstention cap 0.015, Brier 0.25 per class, relative post-cite weight 0.35, abstention token-two margin 0.30 | Lower exposure to refusals while keeping explicit supervision for true missing facts. Give post-citation openings less influence than onset. The cap applies to the shuffled pool, never to individual batches or outputs. |
| Answerable anti-refusal UL 0.40 for onset and 0.40 for one rotating prefix | Keep Cascade calibration while broadening coverage. Only 25 of 78 text FA flags began with a logged prefix. Inspect late denials and partial answers separately. No refusal sampling probability. |
| Frozen-base empty KL 0.15 and plain KL 0.20, independent probability 0.35 each | Retain C2A's general-capability controls. Empty KL excludes abstentions. Generate 48 built-in plain anchors with adapters disabled, up to 192 tokens each. Regenerate from the original base every run. |

The JSON records 12 original pivots and five additions. Four entries come from the shared access helper and eight from C2A. The worker must decode all 17 distinct prefixes and match every penalized suffix including leading spaces. Preserve neutral openings. The five additions are shown with their exact boundaries.

| Preserved text | Penalized continuation |
|---|---|
| `Based on the context, I` | ` cannot determine` |
| `Based on the context, I` | ` don't have information` |
| `Based on the conversation history, I` | ` don't see` |
| `Based on the context provided, I` | ` don't see` |
| `I'm sorry, but the provided context` | ` does not contain` |

## CPU replay and provenance

Keep the commercial-clean v4 manifest and inherited license notices. Mix 7,453 v4 rows once, including all 2,698 W21 rows before capping, plus 240 conflict rows twice for latest-value, temporal and override practice. The v5 train/bank pair contributes 418 rows at 0.05. There is no separate near-miss quota. Exclude both v5 eval splits and all 576 raw-QA rows in `ood288.jsonl` because this loop always renders chat. Preserve authorization filtering.

| Pool or cumulative prefix | Rows | Abstentions | Git | SWE | Exact copy | Required IDs present | Fact spans present |
|---|---:|---:|---:|---:|---:|---:|---:|
| Mixed | 8,351 | 507 | 531 | 608 | 540 | 2,698 | 2,399 |
| Capped | 7,963 | 119 | 531 | 608 | 540 | 2,461 | 2,399 |
| Nonempty | 7,915 | 71 | 531 | 608 | 540 | 2,461 | 2,399 |
| First 480 | 480 | 5 | 30 | 38 | 26 | 144 | 139 |
| First 960 | 960 | 12 | 65 | 70 | 64 | 284 | 273 |
| First 1,440 | 1,440 | 16 | 107 | 107 | 102 | 423 | 408 |

The cap keeps floor(7,844 × 0.015 / 0.985) = 119 negatives. All 48 empty documents are negatives and receive no task loss. The last prefix includes 15 negative twins, one personal missing case and 53 positive twins. These are counts before tokenization and packing skips. Audit accepted counts in `train_summary.json`. The CPU probe tests causal alignment and gradients with a tiny model. It does not validate the Cascade tokenizer, BF16 kernels, memory fit or benchmark scores.

## Reproduce the staging run

Use one Bash shell from a fresh worker root. Set `RECIPE` to the absolute filename of the companion JSON. Place Mindfall revision `70fc3fb090145755c9c881dc0f1d63a71aac046c` under `mindfall`, the recovered trainer, evaluator and matching C1B helper under `code_c2a`, and data at the relative names in `sha256`. Use only those three recovered Python files there to avoid shadowing the pinned shared loader. The CPU replay used Python 3.12, PyTorch 2.16.0 CPU, Transformers 5.27.1 and PEFT 0.22.0. Use a CUDA BF16 build for training. Leave Python assertions enabled.

The patch ranges are one-based and inclusive against the original hash. Apply them in descending order. The block writes only the staged trainer and command plan under the run directory, plus Python bytecode. It imports the real modules and parses all 13 invocations without launching a model.

```bash
set -euo pipefail
export RECIPE="${RECIPE:?Set RECIPE first}"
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
for label, rows, expected in zip(r["order"], [raw, cap, docs, docs[:480], docs[:960], docs[:1440]], r["counts"], strict=True):
    counts = Counter(x["source"] for x in rows)
    got = [len(rows), sum(map(s._row_is_abstain, rows))]
    got += [counts[k] for k in r["columns"][2:8]]
    got += [sum(bool(x.get(k)) for x in rows) for k in r["columns"][8:]]
    assert got == expected, (label, got)
    print(label, got)
assert len(s.CASCADE3_MULTI_TOKEN_REFUSAL_TEMPLATES) == 13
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
assert len(plan) == 13
(trainer.parent/"plan.json").write_text(json.dumps(plan, indent=2))
print("Strict parsing passed for all 13 invocations", j["staged_sha256"])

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
loss.backward()
assert peft_model.emb.weight.grad[1].norm() > 0
peft_model.zero_grad()
access_refusal_entries = [([6,7,8,9],1,"probe")]
args, device, grad_accum, is_abs = a, "cpu", 16, False
tot_counts, step_c, step_pul, step_loss = Counter(), Counter(), 0., 0.
exec(textwrap.dedent(src[src.index("            if not is_abs and access_refusal_entries:"):src.index("            # 8) True Empty")]))
assert step_c["prefix_ul"] == 1 and peft_model.emb.weight.grad[1].norm() > 0
print("Full-context CE and refusal gradients reached the document")
PY
```

## Train and evaluate on the worker

Place the complete original model and tokenizer under `models/cascade3_30b_a3b` and the frozen W21 retriever under `ckpts/p2_retriever`. Record immutable model, tokenizer, retriever, judge and dataset revisions with the run. Cache the cleaned LongMemEval-S dataset and HF judge. Confirm chat rendering with thinking disabled, EOS 11, all 17 decoded boundaries and the expected adapter inventory. Check the first update and longest packs for finite gradients, active checkpointing and peak allocated and reserved memory. Stop on mismatch or OOM. Reject stale outputs.

The plan trains once and runs `hybrid_eval_suite_c2a.py` for every save on `prompt_text_rag` only. Steps 30 and 60 use `checkpoint-30` and `checkpoint-60`. Step 90 uses `adapter_final`. GenCap uses 40 plain prompts with the C2A 128-token decode limit. Locked-120 uses the canonical contiguous Rust tiered v1 manifest, top eight, u_shape, 2,048 document tokens and 256 new tokens. LongMemEval-S uses dense plus BM25 RRF, top eight, u_shape, 2,048 document tokens and 128 new tokens. Judge each trace with the official Wu et al. (ICLR 2025) category prompts via `--judge-backend hf --judge-model Qwen/Qwen2.5-14B-Instruct --bf16`. The HF model supplies the verdicts.

```bash
python - <<'PY'
import json, os, subprocess, sys
from pathlib import Path
j = json.loads(Path(os.environ["RECIPE"]).read_text())
root = Path(j["run"])
plan = json.loads((root/"plan.json").read_text())
assert __debug__ and len(plan) == 13
assert not (root/"train").exists() and not (root/"eval").exists()
for argv in plan:
    subprocess.run([sys.executable, "-u", *argv], check=True)
PY
```

## Promotion

Require all gates on the same save. Require **at least 255/500 Wu (51.0%), 500 valid judgments, zero invalid, at least 9/30 judged _abs, at most 23/470 raw FA (≤5.0%) and at least 37/40 GenCap**. Judge credit and the raw detector can overlap. For strong Locked-120 use C2B's answer F1 ≥0.315 and exact-symbol F1 ≥0.280, plus abstention accuracy ≥0.950 and zero invalid citations. Use unrounded trace means over defined values. Inspect domain breakdowns, evidence coverage, truncation, copy precision and late refusals. Require all canonical IDs, unique traces and matching adapter provenance. The gate replay on archived C2A text traces rejected both saves, reproducing 234/500 with 86 FA at 60 and 245/500 with 78 FA at 90.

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
    assert gc["total"] == g["gencap_total"]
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

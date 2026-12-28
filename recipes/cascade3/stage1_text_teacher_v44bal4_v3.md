# Cascade 3-30B-A3B Stage-1 Plain-Text RAG Teacher v3 (`stage1_text_teacher_v44bal4_v3`)

**CPU replay verified, untrained.** The [machine recipe](stage1_text_teacher_v44bal4_v3.json) embeds the exact trainer (`trainer_sha256=fae7e32f...`), SHA-256 input pins, deterministic CPU replay counts, and verbatim train/eval commands. The [paired `v2` audit](cascade3_s1_v2_forensics.md) documents the causal evidence for each change.

## Fixed Experiment

| Setting | Value |
|---|---|
| Base & Runtime | Fresh unrotated BF16 `nvidia/Nemotron-Labs-Cascade-3-30B-A3B` (`enable_thinking=False`, `eos_id=11`, zero warm-start, `mamba2_chunk_scan` checkpointing + cache-safe MLP GC) |
| Adapter (`r=32/16`) | `6` attention layers `[5, 12, 19, 26, 33, 42]` (`q/k/v/o`, `r=32, alpha=64`) + `23` Mamba-2 `in_proj` (`r=16, alpha=32`) — `47` modules, `8,516,608` trainable params |
| Optimizer | AdamW, `attn_lr=3e-5`, `mamba_lr=1.2e-5`, `warmup_ratio=0.10`, cosine decay, `weight_decay=0.01`, `max_grad_norm=1.0`, `180` steps (`save_steps=45` -> `45, 90, 135, 180`), `grad_accum=16`, `seed=6245` |
| Data & Transforms | `v44_balanced_v4` (`7,453`, with `447` code rows enriched **in-place** on their natural questions — zero synthetic prompt triggers — to include the supporting verbatim fenced code excerpt) + `multidoc_conflict_sft_v2 × 2` (`480`) — all random 5-digit `[mem:<id>]` remapped (`seed=516`) — mixed with `v5_cf_train` + `v5_cf_bank` (`cf_mix_ratio=0.05`, `ood288` excluded); `max_abstain_frac=0.02`, `2,048` doc / `1,024` QA tokens, 8-chunk distractor padding (`p=0.80`, `gold_rank0=0.80`), `u_shape` (`p=0.90`) |
| Citation & Refusal Controls | `--trailing-citations` (`5,159` trailing-line + `2,009` `"Memory "` subject + `654` inline + `99` negative; `0` citation-first positives), `--forced-bare-cite-eos-weight 0.50 --forced-bare-cite-eos-prob 0.50`, single calibrated `--prefix-ul-weight 0.25 --prefix-ul-prob 0.50` (23 boundary-verified templates, `1-in-4` dominant rotation), `--hard-pos-brier-weight 0 --hard-pos-anti-refusal-ul-weight 0 --abstain-brier-weight 0`, `--abstain-token2-margin-weight 0.25`, `--symbol-loss-weight 3.0` |
| Retention Anchors | `--plain-anchor-weight 0.35 --plain-anchor-max-new-tokens 192` + `--base-kl-anchor-weight 0.20 --empty-anchor-base-teacher`, `--anchor-prob 0.50` |

## Verified CPU Replay (`seed=6245`)

- Raw mixed pool: `8,351` (`529` abstentions) -> capped (`max_abstain_frac=0.02`): `7,981` (`159` abstentions) -> nonempty: `7,921` (`99` abstentions, `495` fenced rows; `trailing=5,159`, `subject=2,009`, `inline=654`, `negative=99`, `0` citation mismatches, `0` citation-first positive targets).

| Cumulative Draws (`Step`) | Abstentions | Fenced Excerpts | `git` | `swe` | `symbol` | `nearmiss_abs` | `nearmiss_pos` | `req_ids` | `fact_spans` |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `720` (`45`) | 11 | 47 | 47 | 48 | 48 | 11 | 27 | 245 | 234 |
| `1,440` (`90`) | 18 | 105 | 99 | 114 | 105 | 17 | 49 | 467 | 450 |
| `2,160` (`135`) | 30 | 156 | 150 | 167 | 151 | 28 | 76 | 708 | 680 |
| `2,880` (`180`) | 40 | 187 | 204 | 209 | 194 | 37 | 105 | 934 | 897 |

## Stage, CPU Replay, Train & Evaluate

From the worker root containing `mindfall/`, `code_c2a/`, `data/`, `models/cascade3_30b_a3b/`, and `ckpts/p2_retriever/`:

```bash
set -euo pipefail
RECIPE=/path/to/stage1_text_teacher_v44bal4_v3.json
RUN=runs/cascade3_stage1_text_teacher_v44bal4_v3
mkdir -p "$RUN"
python - "$RECIPE" "$RUN/cascade3_s1_v3.py" <<'PY'
import hashlib, json, sys
from pathlib import Path
c = json.loads(Path(sys.argv[1]).read_text())
src = "\n".join(c["trainer_lines"]) + "\n"
if hashlib.sha256(src.encode()).hexdigest() != c["trainer_sha256"]:
    raise ValueError("trainer_sha256 drift")
Path(sys.argv[2]).write_text(src)
PY
python -m py_compile "$RUN/cascade3_s1_v3.py"
export PYTHONPATH="$PWD/mindfall/train:$PWD/code_c2a${PYTHONPATH:+:$PYTHONPATH}"

# 1. Exact CPU replay before launching GPU
python - "$RECIPE" <<'PY'
import json, subprocess, sys
c = json.loads(open(sys.argv[1]).read())
out = subprocess.check_output([sys.executable, *c["commands"]["train"], "--cpu-replay"], text=True)
assert json.loads(out[out.index("{"):]) == c["cpu_replay"]
print("CPU_REPLAY_EXACT_MATCH")
PY

# 2. Launch 180-step GPU training + evaluate all 4 checkpoints (45, 90, 135, 180)
python -u $(python -c 'import json,shlex,sys; print(" ".join(shlex.quote(x) for x in json.load(open(sys.argv[1]))["commands"]["train"]))' "$RECIPE")
```

## Promotion Gates (Same Checkpoint)

- **Wu 2025 (`500/500, inv=0`, local HF `Qwen/Qwen2.5-14B-Instruct`):** `>= 255/500 (51.0%)`, `_abs >= 9/30 (30.0%)`, `FA <= 23/470 (5.0%)`, **`0` bare citations (both `bare_raw` AND `bare_norm`)**.
- **`GenCap 128`:** `>= 37/40`.
- **`Locked-120` (`120/120, inv=0`):** `symF1 >= 0.280`, `ansF1 >= 0.315`, `abs >= 0.950`, **`0` bare citations (both `bare_raw` AND `bare_norm`)**.
- **Required diagnostic checks on every checkpoint (apples-to-apples within the same suite & normalization):** report `bare_raw`, `bare_norm` (catching truncated `[mem:6` spam loops), `>= 5`-citation counts, and unclosed code fences at `max_new_tokens`. Never compare `LME-500` counts directly against `Locked-120` counts.

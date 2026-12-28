# Qwen4 Stage-1 Plain-Text RAG Teacher v3 (`qwen4_stage1_text_teacher_v44bal4_v3`)

**CPU replay & 4-layer `Qwen4MoeForCausalLM` gradient probe verified, untrained.** The [machine recipe](stage1_text_teacher_v44bal4_v3.json) embeds the exact trainer (`trainer_sha256=a3abe620...`), pinned input digests, CPU verification stats, and evaluation commands.

## Motivation (Live Forensic Evidence from `qwen4_s1_v2`)

`qwen4_s1_v2` (`r=8`, `lr=2e-5`, `50` steps, `anti_refusal_weight=0.40`) cleanly cured **every non-FA failure mode**:
- **`GenCap 192`:** cleared **`36/40`** at `eval-50` (`coding 9, cs 9, math 10, instr 8`).
- **Bare citations:** **`0`** across every evaluated checkpoint and suite (`eval-10/30/40/50` `Locked-120` and `eval-50`/`eval-40` `LME-500`).
- **`Locked-120`:** cleared all Q1B text floors (`eval-50: 0.2108/0.1980/0.6500`, `eval-30: 0.2298/0.1960/0.6750`, `eval-10: 0.2487/0.1955`).

However, live forensic inspection of `eval-50`'s first `250` traces (`FA = 76/232 = 32.76%`, `multi-session 41.3%`, `temporal-reasoning 41.2%`; full `500/500`: `284/500, inv=0, FA=127/470=27.02%`) showed **minimal phrase substitution**: **`63/76 (82.9%)`** strictly started with one of the 6 penalized prefixes (`70/76 = 92.1%` by substring match; `74/76 = 97.4%` including broader `"Based on..."` openings). Because `v2` only trained `r=8` on `10` QSA layers (`1.72M` params = `0.0049%` of 35B) for `50` steps at `lr=2e-5`, it was capacity- and step-limited against the frozen 35B refusal prior.

## Post-Train Caveats & Required Held-Out Verification

- **Train-time UL collapse (first-5 vs last-5 steps of `v3`):** `first_tok_p` fell from `49.99% → 0.098%` (`~511×`), and joint suffix probability fell `~547,000×` (`step 120` single-step `first_tok_p=0.069%`, `joint_p=5.19e-6`). Teacher-forced training collapse does **not** prove held-out FA suppression until full `LME-500` and `Locked-120` evaluations land.
- **Over-suppression watch (`_abs` recall):** Only `24/1,920` committed training rows were abstentions; verify held-out `_abs` recall explicitly against `v2`'s `24/30` (`>= 9/30` gate) to catch any Cascade 3 `v2`-style over-suppression.
- **Checkpoint divergence & Stage-2 MHSP compatibility (verified):** `GenCap 192` rose from `34/40` (`eval-30`) to `37/40` (`eval-120`); compare full retrieval metrics across all 4 checkpoints (`30/60/90/120`), check both `bare_raw` and `bare_norm` + `>= 5`-citation counts + unclosed code fences. Static audit of Stage-2 MHSP trainers (`qwen4_q1d_s2.py`, `qwen4_q1b_batch10.py`, `qwen4_mhsp_runtime.py`) confirmed **zero hardcoded `r=8` / `1,720,320` rank assertions** (adapters load dynamically via `PeftModel.from_pretrained` and `load_adapter`); scaling `r=8 → r=32` (`+5.16M` QSA params) adds only `~83 MB` (`0.08 GiB`) across BF16 student + FP32 AdamW + frozen BF16 teacher against `56.5 GiB` H200 VRAM headroom (`v3` peaked at `87.3 / 143.8 GiB`).

## Fixed Experiment (`v3` Upgrades Over `v2`)

| Setting | `v2` | `v3` |
|---|---|---|
| Base & Kernels | BF16 `Qwen/Qwen4-35B-A3B` (`c93e56b8...`), `triton==3.7.1`, `fla_gdn_enabled=True`, CPU PLE, `layer.mlp` GC | Identical |
| LoRA (`10` QSA layers, `q/k/v/o`) | `r=8, alpha=16` (`1,720,320` params, `80` tensors) | **`r=32, alpha=64` (`6,881,280` params, `80` tensors — `4×` capacity)** |
| Schedule (`grad_accum=16`, `seed=55`) | `lr=2e-5`, `5` warmup, `50` steps (`save 10`) | **`lr=4e-5`, `8` warmup, `120` steps (`save 30` -> `30, 60, 90, 120`)** |
| Mean Per-Token Refusal UL | `0.40 × 1.0`, weights `[60, 28, 7, 2, 1, 2]` | **`0.80 × 1.0`, weights `[48, 25, 18, 6, 2, 1]`** (matched to `eval-50` live FA histogram) |
| Bare-Citation Guard | Trailing citations + forced bare-EOS UL (`0.50 × 0.50`) | Identical (already proved `0` bare across all suites) |
| Code Grounding & ID Hygiene | Raw `v44_balanced_v4` (`7,453`) + conflict `×2` (`480`) | **In-place `447` verbatim fenced code excerpts on natural questions (zero synthetic triggers) + random 5-digit `[mem:<id>]` remapping (`seed=516`)** |
| Frozen-Base Plain Anchor | `0.50 × 0.75` (`96` tok) | **`0.60 × 0.75` (`96` tok)** to lock `GenCap >= 36/40` at `4×` capacity / `2×` LR |

## Verified CPU Replay & 4-Layer `Qwen4MoeForCausalLM` Gradient Probe

- Pool replay (`seed=55`, `max_abstain_frac=0.015`): `7,933` pre-cap (`339` abstentions) -> `7,709` post-cap (`115` abstentions, `224` dropped), `36,467` distractor blocks, `2,500` required-ID rows, `2,399` fact-span rows, `48` GenCap-disjoint anchors.
- Target modes (`0` citation mismatches, `0` citation-first positive targets): `trailing=5,159`, `subject=2,009`, `inline=426`, `negative=115`.
- 4-layer `Qwen4MoeForCausalLM` (`r=32/64`) analytic gradient check:
  - Weighted CE: `loss=5.544436`, `grad_norm=1.290132`, `max_abs_err=1.49e-8`
  - Refusal suffix UL: `loss=0.004021`, `grad_norm=0.004771`, `max_abs_err=2.33e-10`
  - Plain anchor KL: `loss=0.001282`, `grad_norm=0.013625`, `max_abs_err=6.82e-10`
  - Forced bare-EOS UL: `loss=0.004345`, `grad_norm=0.008172`, `max_abs_err=4.66e-10`
  - Mean-token vs joint-product UL gradient ratio: **`3,366.999`**

## Stage, CPU Replay, Train & Evaluate

Identical staging block to `v2` using `RECIPE=.../stage1_text_teacher_v44bal4_v3.json` and `RUN="$PWD/qwen4_s1_v3"`, saving and evaluating `checkpoint-{30, 60, 90, 120}` with staged `suite.py` (`triton==3.7.1`, `fla_gdn_enabled=True`) and `eval_longmemeval_s.py` (`--judge-backend hf Qwen/Qwen2.5-14B-Instruct`).

## Selection Gates (Same Checkpoint)

- **Wu 2025 (`500/500, inv=0`):** `>= 300/500`, `_abs >= 9/30`, `FA <= 23/470 (5.0%)`, `0` bare citations.
- **`GenCap 192`:** `>= 36/40`.
- **`Locked-120` (`120/120, inv=0`):** `symF1 >= 0.2067`, `ansF1 >= 0.1895`, `abs >= 0.5667`, `0` bare citations.

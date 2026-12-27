# Qwen4-35B-A3B (`qwen4_35b`) Leaderboard

- **Partition:** `db/qwen4/` + `ledger/qwen4/` (embedded MongrelDB + DataFusion SQL)
- **Counts:** `10` runs (`10` `commercial_clean`, `0` `research_only_squad2`), `13` checkpoints, `2` failure traces, `7` active retired-hypothesis guards

## Commercial-Clean Evaluated Checkpoints

| Checkpoint | Run | Step | Status | Wu25 | Non-Abs | _abs | FA | Multi | Temp | GenCap | L120 Sym | L120 Ans | HP500 F1 | Suite 1 |
|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `qwen4_q1b_clean_b10_ckpt50` | `qwen4_q1b_clean_b10` | 50 | `completed` | 57.52% | 55.86% | 83.33% | 28.72% | 36.84% | 51.88% | 35/40 | 0.1942 | 0.1872 | — | 0/600 |
| `qwen4_q1c_a_ctrl_reful0_2048_512_lr5e6_ckpt20` | `qwen4_q1c_a_ctrl_reful0_2048_512_lr5e6` | 20 | `completed` | 56.91% | 55.44% | 80.00% | 28.09% | 36.84% | 47.37% | 32/40 | — | — | — | — |
| `qwen4_step_q1_rag_final60` | `qwen4_step_q1_clean_text_rag` | 60 | `baseline` | 56.80% | 54.89% | 86.67% | 30.85% | 35.34% | 50.38% | 35/40 | 0.2148 | — | 0.1085 | — |
| `qwen4_q1c_b_pg4_3_q1_0abs_ar15_access_ckpt30` | `qwen4_q1c_b_pg4_3_q1_0abs_ar15_access` | 30 | `completed` | 56.60% | 55.11% | 80.00% | 28.72% | 36.84% | 46.62% | — | — | — | — | — |
| `qwen4_q1c_a_ctrl_reful0_2048_512_lr5e6_ckpt10` | `qwen4_q1c_a_ctrl_reful0_2048_512_lr5e6` | 10 | `completed` | 56.60% | 54.89% | 83.33% | 30.00% | 36.09% | 48.12% | 36/40 | — | — | — | — |
| `qwen4_step_q1_mhsp_final60` | `qwen4_step_q1_mhsp_zeroshot` | 60 | `completed` | 56.31% | 54.16% | 90.00% | 30.21% | 36.09% | 45.11% | 35/40 | 0.2312 | — | 0.1068 | — |
| `qwen4_q1c_b_reful15_acc_2048_512_lr5e6_ckpt20` | `qwen4_q1c_b_reful15_acc_2048_512_lr5e6` | 20 | `completed` | 56.31% | 54.80% | 80.00% | 28.51% | 37.59% | 51.13% | 33/40 | — | — | — | — |
| `qwen4_q1d_a_privfilter_antifa_ckpt20` | `qwen4_q1d_a_privfilter_antifa` | 20 | `running` | 56.20% | 54.89% | 76.67% | 28.94% | 36.84% | 47.37% | 33/40 | — | — | — | — |
| `qwen4_q1d_b_noprivkl_purece_w21_ckpt20` | `qwen4_q1d_b_noprivkl_purece_w21` | 20 | `completed` | 55.91% | 54.37% | 80.00% | 30.43% | 33.08% | 48.12% | 34/40 | — | — | — | — |
| `qwen4_q1c_b_reful15_acc_2048_512_lr5e6_ckpt10` | `qwen4_q1c_b_reful15_acc_2048_512_lr5e6` | 10 | `completed` | 55.60% | 54.04% | 80.00% | 28.72% | 35.34% | 47.37% | 33/40 | — | — | — | — |
| `qwen4_q1d_b_noprivkl_purece_w21_ckpt10` | `qwen4_q1d_b_noprivkl_purece_w21` | 10 | `completed` | 55.20% | 53.40% | 83.33% | 31.28% | 36.84% | 46.62% | — | — | — | — | — |
| `qwen4_base_frozen_mhsp` | `qwen4_base_frozen` | 0 | `baseline` | — | — | — | — | — | — | — | 0.2289 | 0.1973 | — | 0/50 |
| `qwen4_q1a_final80` | `qwen4_q1a_attn_r8` | 80 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | 0/50 |

## Active / Paused Runs

| Run | Status | Host | Scope | r | LR | Steps | Notes |
|---|---|---|---|---:|---:|---:|---|
| `qwen4_q1d_a_privfilter_antifa` | `running` | `h200-1` | `qsa_plus_gdn` | 8 | 4.0e-6 | 30 | Controlled Q1D-A ablation (refusal-filtered priv_kl=0.35 + same_rag_kl=0.25 + ref_ul=0.08, 30/30 done): ckpt20 Wu25 56.20% (281/500, inv=0, -6 Qs vs Q1B ckpt50, FA 28.94%, GenCap 33/40); ckpt10 eval live on H200-1. |

## Live Pareto Frontier (`model=qwen4_35b`, `commercial_only=true`)

**Reference Text-RAG Baseline (`qwen4_step_q1_clean_text_rag`):** `L120=0.2148`, `HP(hp500) F1=0.1085 / EM=— / hit=84.0%`, `Wu25=56.80% (non-abs=54.89%, _abs=86.7%, FA=30.85%)`

| Checkpoint | Tier | Gate | L120 (ΔRAG) | HP F1 (ΔRAG) | HP hit (ΔRAG) | Wu25 (ΔRAG) | Multi | `_abs` | FA |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| `qwen4_q1b_clean_b10_ckpt50` | `commercial_clean` | 35/40, S1:0 | 0.1942 (-2.06pp) | — (—) | — (—) | 57.52% (+0.72pp) | 36.8% | 83.3% | 28.72% |


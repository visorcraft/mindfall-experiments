# Qwen4-35B-A3B (`qwen4_35b`) Leaderboard

- **Partition:** `db/qwen4/` + `ledger/qwen4/` (embedded MongrelDB + DataFusion SQL)
- **Counts:** `12` runs (`12` `commercial_clean`, `0` `research_only_squad2`), `18` checkpoints, `4` failure traces, `8` active retired-hypothesis guards

## Commercial-Clean Evaluated Checkpoints

| Checkpoint | Run | Step | Status | Wu25 | Non-Abs | _abs | FA | Multi | Temp | GenCap | L120 Sym | L120 Ans | HP500 F1 | Suite 1 |
|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `qwen4_q1d_a_privfilter_antifa_ckpt10` | `qwen4_q1d_a_privfilter_antifa` | 10 | `completed` | 57.80% | 55.96% | 86.67% | 28.72% | 40.60% | 49.62% | 34/40 | — | — | — | — |
| `qwen4_q1b_clean_b10_ckpt50` | `qwen4_q1b_clean_b10` | 50 | `completed` | 57.52% | 55.86% | 83.33% | 28.72% | 36.84% | 51.88% | 35/40 | 0.1942 | 0.1872 | — | 0/600 |
| `qwen4_q1c_a_ctrl_reful0_2048_512_lr5e6_ckpt20` | `qwen4_q1c_a_ctrl_reful0_2048_512_lr5e6` | 20 | `completed` | 56.91% | 55.44% | 80.00% | 28.09% | 36.84% | 47.37% | 32/40 | — | — | — | — |
| `qwen4_step_q1_rag_final60` | `qwen4_step_q1_clean_text_rag` | 60 | `baseline` | 56.80% | 54.89% | 86.67% | 30.85% | 35.34% | 50.38% | 35/40 | 0.2148 | — | 0.1085 | — |
| `qwen4_q1c_b_pg4_3_q1_0abs_ar15_access_ckpt30` | `qwen4_q1c_b_pg4_3_q1_0abs_ar15_access` | 30 | `completed` | 56.60% | 55.11% | 80.00% | 28.72% | 36.84% | 46.62% | — | — | — | — | — |
| `qwen4_q1c_a_ctrl_reful0_2048_512_lr5e6_ckpt10` | `qwen4_q1c_a_ctrl_reful0_2048_512_lr5e6` | 10 | `completed` | 56.60% | 54.89% | 83.33% | 30.00% | 36.09% | 48.12% | 36/40 | — | — | — | — |
| `qwen4_step_q1_mhsp_final60` | `qwen4_step_q1_mhsp_zeroshot` | 60 | `completed` | 56.31% | 54.16% | 90.00% | 30.21% | 36.09% | 45.11% | 35/40 | 0.2312 | — | 0.1068 | — |
| `qwen4_q1c_b_reful15_acc_2048_512_lr5e6_ckpt20` | `qwen4_q1c_b_reful15_acc_2048_512_lr5e6` | 20 | `completed` | 56.31% | 54.80% | 80.00% | 28.51% | 37.59% | 51.13% | 33/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal4_ckpt50` | `qwen4_stage1_text_teacher_v44bal4` | 50 | `rejected_non_champion` | 56.20% | 54.26% | 86.67% | 30.64% | 35.34% | 46.62% | 34/40 | 0.2142 | 0.1896 | — | — |
| `qwen4_q1d_a_privfilter_antifa_ckpt20` | `qwen4_q1d_a_privfilter_antifa` | 20 | `completed` | 56.20% | 54.89% | 76.67% | 28.94% | 36.84% | 47.37% | 33/40 | — | — | — | — |
| `qwen4_q1d_b_noprivkl_purece_w21_ckpt20` | `qwen4_q1d_b_noprivkl_purece_w21` | 20 | `completed` | 55.91% | 54.37% | 80.00% | 30.43% | 33.08% | 48.12% | 34/40 | — | — | — | — |
| `qwen4_q1c_b_reful15_acc_2048_512_lr5e6_ckpt10` | `qwen4_q1c_b_reful15_acc_2048_512_lr5e6` | 10 | `completed` | 55.60% | 54.04% | 80.00% | 28.72% | 35.34% | 47.37% | 33/40 | — | — | — | — |
| `qwen4_q1d_b_noprivkl_purece_w21_ckpt10` | `qwen4_q1d_b_noprivkl_purece_w21` | 10 | `completed` | 55.20% | 53.40% | 83.33% | 31.28% | 36.84% | 46.62% | — | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal4_ckpt25` | `qwen4_stage1_text_teacher_v44bal4` | 25 | `rejected_non_champion` | 55.00% | 53.19% | 83.33% | 30.43% | 35.34% | 46.62% | 33/40 | 0.2053 | 0.1983 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_ckpt75` | `qwen4_stage1_text_teacher_v44bal4` | 75 | `rejected_non_champion` | 50.70% | 48.83% | 80.00% | 28.72% | 34.59% | 38.35% | 35/40 | 0.2234 | 0.1916 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_ckpt100` | `qwen4_stage1_text_teacher_v44bal4` | 100 | `rejected_non_champion` | 46.29% | 43.71% | 86.67% | 27.45% | 27.82% | 39.10% | 34/40 | 0.2109 | 0.1863 | — | — |
| `qwen4_base_frozen_mhsp` | `qwen4_base_frozen` | 0 | `baseline` | — | — | — | — | — | — | — | 0.2289 | 0.1973 | — | 0/50 |
| `qwen4_q1a_final80` | `qwen4_q1a_attn_r8` | 80 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | 0/50 |

## Active / Paused Runs

| Run | Status | Host | Scope | r | LR | Steps | Notes |
|---|---|---|---|---:|---:|---:|---|
| `qwen4_stage1_text_teacher_v44bal4_v2` | `running` | `hopper-ph200-n7` | `qsa_10L_r8` | 8 | 2.0e-5 | 50 | Fresh-from-base Qwen4 Stage-1 plain-text teacher v2 (trailing citation headers + forced bare-EOS UL 0.50x0.50 + mean per-token suffix UL 0.40x1.0 + 96-tok plain anchor 0.50x0.75, 50 steps): 50/50 train complete in 22.3m (mean_tok_ul 30.39->6.30, joint_p 43.3%->5.8%, forced_eos 2.40->0.56, 5/5 ckpts triple-verified); 4-H200 parallel eval live (eval-50 already cleared GenCap 36/40 + Locked-120 0.2108/0.1980/0.6500 with 0 bare cites; LME-500 running across eval-50/40/30/10). |

## Live Pareto Frontier (`model=qwen4_35b`, `commercial_only=true`)

**Reference Text-RAG Baseline (`qwen4_step_q1_clean_text_rag`):** `L120=0.2148`, `HP(hp500) F1=0.1085 / EM=— / hit=84.0%`, `Wu25=56.80% (non-abs=54.89%, _abs=86.7%, FA=30.85%)`

| Checkpoint | Tier | Gate | L120 (ΔRAG) | HP F1 (ΔRAG) | HP hit (ΔRAG) | Wu25 (ΔRAG) | Multi | `_abs` | FA |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| `qwen4_q1b_clean_b10_ckpt50` | `commercial_clean` | 35/40, S1:0 | 0.1942 (-2.06pp) | — (—) | — (—) | 57.52% (+0.72pp) | 36.8% | 83.3% | 28.72% |


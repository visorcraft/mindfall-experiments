# Cascade 3-30B-A3B (`cascade3_30b`) Leaderboard

- **Partition:** `db/cascade3/` + `ledger/cascade3/` (embedded MongrelDB + DataFusion SQL)
- **Counts:** `19` runs (`18` `commercial_clean`, `1` `research_only`), `53` checkpoints, `17` failure traces, `8` active retired-hypothesis guards

## Commercial-Clean Evaluated Checkpoints

| Checkpoint | Run | Step | Status | Wu25 | Non-Abs | _abs | FA | Multi | Temp | GenCap | L120 Sym | L120 Ans | HP500 F1 | Suite 1 |
|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `cascade3_stage1_text_teacher_v44bal5_v5_ckpt180` | `cascade3_stage1_text_teacher_v44bal5_v5` | 180 | `completed` | 49.80% | 49.79% | 50.00% | 5.11% | 39.85% | 39.10% | 36/40 | 0.1598 | 0.1860 | — | — |
| `cascade3_stage1_text_teacher_v44bal5_v5_ckpt45` | `cascade3_stage1_text_teacher_v44bal5_v5` | 45 | `completed` | 48.80% | 49.57% | 36.67% | 2.13% | 36.84% | 36.09% | 36/40 | 0.1757 | 0.2183 | — | — |
| `cascade3_stage1_text_teacher_v44bal5_v5_ckpt135` | `cascade3_stage1_text_teacher_v44bal5_v5` | 135 | `completed` | 48.70% | 48.40% | 53.33% | 6.60% | 35.34% | 42.11% | 36/40 | 0.1491 | 0.1783 | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v9_ckpt225` | `cascade3_stage1_text_teacher_v44bal7_v9` | 225 | `completed` | 48.60% | 50.43% | 20.00% | 2.34% | 36.09% | 44.36% | 37/40 | 0.3102 | 0.2719 | — | — |
| `cascade3_stage1_text_teacher_v44bal5_v5_ckpt90` | `cascade3_stage1_text_teacher_v44bal5_v5` | 90 | `completed` | 48.20% | 48.72% | 40.00% | 3.83% | 32.33% | 42.86% | 36/40 | 0.1437 | 0.2036 | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v9_ckpt135` | `cascade3_stage1_text_teacher_v44bal7_v9` | 135 | `completed` | 48.00% | 49.57% | 23.33% | 1.28% | 34.59% | 41.35% | 37/40 | 0.3400 | 0.2800 | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v9_ckpt180` | `cascade3_stage1_text_teacher_v44bal7_v9` | 180 | `completed` | 48.00% | 49.36% | 26.67% | 1.70% | 37.59% | 36.84% | 37/40 | 0.3298 | 0.2894 | — | — |
| `cascade3_c2a_w21_antifa_v2_ckpt90` | `cascade3_c2a_w21_antifa_v2` | 90 | `completed` | 47.20% | 45.96% | 66.67% | 15.32% | 37.59% | 35.34% | 38/40 | 0.2021 | 0.2023 | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v10_ckpt135` | `cascade3_stage1_text_teacher_v44bal7_v10` | 135 | `completed` | 46.60% | 48.09% | 23.33% | 1.91% | 38.35% | 42.11% | 39/40 | 0.2731 | 0.2657 | — | — |
| `cascade3_stage1_text_teacher_v44bal6_v6_ckpt90` | `cascade3_stage1_text_teacher_v44bal6_v6` | 90 | `completed` | 46.00% | 47.02% | 30.00% | 1.70% | 30.83% | 36.84% | 37/40 | 0.2964 | 0.2693 | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v11_ckpt45` | `cascade3_stage1_text_teacher_v44bal7_v11` | 45 | `running` | 45.40% | 44.68% | 56.67% | 15.53% | 30.83% | 30.08% | 36/40 | 0.1860 | 0.2188 | — | — |
| `cascade3_stage1_text_teacher_v44bal4_v3_ckpt180` | `cascade3_stage1_text_teacher_v44bal4_v3` | 180 | `completed` | 45.40% | 45.11% | 50.00% | 0.64% | 33.83% | 31.58% | 38/40 | 0.1838 | 0.2021 | — | — |
| `cascade3_c2a_w21_antifa_v2_ckpt60` | `cascade3_c2a_w21_antifa_v2` | 60 | `completed` | 45.40% | 43.62% | 73.33% | 18.72% | 35.34% | 31.58% | 38/40 | 0.1606 | 0.1940 | — | — |
| `cascade3_stage1_text_teacher_v44bal4_v2_ckpt180` | `cascade3_stage1_text_teacher_v44bal4_v2` | 180 | `rejected_non_champion` | 45.20% | 47.45% | 10.00% | 0.21% | 33.08% | 36.09% | 35/40 | 0.1965 | 0.2195 | — | — |
| `cascade3_stage1_text_teacher_v44bal6_v6_ckpt225` | `cascade3_stage1_text_teacher_v44bal6_v6` | 225 | `completed` | 44.80% | 46.60% | 16.67% | 1.28% | 31.58% | 37.59% | 36/40 | 0.3256 | 0.2766 | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v9_ckpt90` | `cascade3_stage1_text_teacher_v44bal7_v9` | 90 | `completed` | 44.60% | 45.53% | 30.00% | 3.62% | 35.34% | 39.10% | 38/40 | 0.2810 | 0.2625 | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v10_ckpt180` | `cascade3_stage1_text_teacher_v44bal7_v10` | 180 | `completed` | 44.40% | 45.96% | 20.00% | 1.91% | 33.83% | 37.59% | 38/40 | 0.3168 | 0.2584 | — | — |
| `cascade3_stage1_text_teacher_v44bal4_v2_ckpt135` | `cascade3_stage1_text_teacher_v44bal4_v2` | 135 | `rejected_non_champion` | 44.20% | 46.60% | 6.67% | 0.64% | 33.08% | 33.08% | 37/40 | 0.1988 | 0.2203 | — | — |
| `cascade3_stage1_text_teacher_v44bal4_v3_ckpt45` | `cascade3_stage1_text_teacher_v44bal4_v3` | 45 | `completed` | 43.80% | 44.68% | 30.00% | 5.11% | 27.07% | 31.58% | 37/40 | 0.2230 | 0.2250 | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v10_ckpt90` | `cascade3_stage1_text_teacher_v44bal7_v10` | 90 | `completed` | 43.60% | 43.40% | 46.67% | 12.55% | 33.08% | 36.84% | 38/40 | 0.2915 | 0.2587 | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v8_ckpt45` | `cascade3_stage1_text_teacher_v44bal7_v8` | 45 | `completed` | 43.60% | 44.26% | 33.33% | 4.68% | 29.32% | 24.81% | 37/40 | 0.1707 | 0.2090 | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v11_ckpt90` | `cascade3_stage1_text_teacher_v44bal7_v11` | 90 | `running` | 43.40% | 42.13% | 63.33% | 13.83% | 30.08% | 38.35% | 37/40 | 0.2718 | 0.2489 | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v10_ckpt225` | `cascade3_stage1_text_teacher_v44bal7_v10` | 225 | `completed` | 43.20% | 44.68% | 20.00% | 1.49% | 32.33% | 37.59% | 37/40 | 0.3362 | 0.2795 | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v8_ckpt180` | `cascade3_stage1_text_teacher_v44bal7_v8` | 180 | `completed` | 43.20% | 42.77% | 50.00% | 4.68% | 33.08% | 34.59% | 37/40 | 0.2719 | 0.2567 | — | — |
| `cascade3_stage1_text_teacher_v44bal4_v3_ckpt90` | `cascade3_stage1_text_teacher_v44bal4_v3` | 90 | `completed` | 43.09% | 43.71% | 33.33% | 0.43% | 27.82% | 27.07% | 38/40 | 0.1914 | 0.2042 | — | — |
| `cascade3_stage1_text_teacher_v44bal4_v2_ckpt90` | `cascade3_stage1_text_teacher_v44bal4_v2` | 90 | `rejected_non_champion` | 43.00% | 45.53% | 3.33% | 0.21% | 30.83% | 31.58% | 36/40 | 0.1503 | 0.1971 | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v8_ckpt90` | `cascade3_stage1_text_teacher_v44bal7_v8` | 90 | `completed` | 41.60% | 42.55% | 26.67% | 4.68% | 30.83% | 25.56% | 38/40 | 0.2348 | 0.2326 | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v7_ckpt90` | `cascade3_stage1_text_teacher_v44bal7_v7` | 90 | `completed` | 41.20% | 41.91% | 30.00% | 2.98% | 28.57% | 26.32% | 37/40 | 0.2578 | 0.2649 | — | — |
| `cascade3_stage1_text_teacher_v44bal4_ckpt90` | `cascade3_stage1_text_teacher_v44bal4` | 90 | `rejected_non_champion` | 39.60% | 36.60% | 86.67% | 44.47% | 24.81% | 25.56% | 36/40 | 0.1557 | 0.1725 | — | — |
| `cascade3_stage1_text_teacher_v44bal4_ckpt60` | `cascade3_stage1_text_teacher_v44bal4` | 60 | `rejected_non_champion` | 38.68% | 35.82% | 83.33% | 44.26% | 24.81% | 22.56% | 36/40 | 0.1578 | 0.1720 | — | — |
| `cascade3_stage1_text_teacher_v44bal4_ckpt30` | `cascade3_stage1_text_teacher_v44bal4` | 30 | `rejected_non_champion` | 36.60% | 33.83% | 80.00% | 47.45% | 22.56% | 20.30% | 37/40 | 0.1531 | 0.1738 | — | — |
| `cascade3_c1d_s2_facut_ckpt30` | `cascade3_c1d_s2_facut` | 30 | `rejected_non_champion` | 34.80% | 31.28% | 90.00% | 42.55% | 21.80% | 20.30% | 38/40 | 0.1476 | 0.1668 | 0.2757 | 0/400 |
| `cascade3_base_frozen_text_rag` | `cascade3_base_frozen` | 0 | `baseline` | 34.60% | 31.49% | 83.33% | 51.06% | 20.30% | 17.29% | 35/40 | — | — | — | — |
| `cascade3_c1c_clean_vjp_b10_ckpt60` | `cascade3_c1c_clean_vjp_b10` | 60 | `completed` | 34.20% | 30.85% | 86.67% | 48.51% | 23.31% | 18.05% | 37/40 | 0.1714 | 0.1685 | 0.2585 | — |
| `cascade3_stage1_text_teacher_v44bal4_v2_ckpt45` | `cascade3_stage1_text_teacher_v44bal4_v2` | 45 | `rejected_non_champion` | 33.40% | 35.53% | 0.00% | 0.43% | 18.80% | 20.30% | 33/40 | 0.1516 | 0.1880 | — | — |
| `cascade3_c1c_clean_vjp_b10_ckpt30` | `cascade3_c1c_clean_vjp_b10` | 30 | `completed` | 33.40% | 29.57% | 93.33% | 48.94% | 23.31% | 16.54% | 39/40 | 0.1394 | 0.1593 | 0.2455 | — |
| `cascade3_c1_clean_chsp_final60` | `cascade3_c1_clean_chsp` | 60 | `completed` | 32.60% | — | 90.00% | 50.00% | 21.80% | 18.10% | 38/40 | 0.1560 | 0.1633 | 0.2548 | — |
| `cascade3_c1_clean_rag_final60` | `cascade3_c1_clean_text_rag` | 60 | `baseline` | 32.00% | — | 83.33% | 50.00% | 18.10% | 14.30% | 38/40 | 0.1405 | 0.1560 | — | — |
| `cascade3_base_frozen_no_rag` | `cascade3_base_frozen` | 0 | `baseline` | 5.60% | 1.28% | 73.33% | 83.62% | 6.02% | 3.76% | — | — | — | — | — |
| `cascade3_stage1_text_teacher_v44bal6_v6_ckpt135` | `cascade3_stage1_text_teacher_v44bal6_v6` | 135 | `completed` | — | — | — | — | — | — | 39/40 | 0.3301 | 0.2725 | — | — |
| `cascade3_stage1_text_teacher_v44bal6_v6_ckpt180` | `cascade3_stage1_text_teacher_v44bal6_v6` | 180 | `completed` | — | — | — | — | — | — | 38/40 | 0.3049 | 0.2640 | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v7_ckpt45` | `cascade3_stage1_text_teacher_v44bal7_v7` | 45 | `completed` | — | — | — | — | — | — | 37/40 | 0.2318 | 0.2375 | — | — |
| `cascade3_stage1_text_teacher_v44bal4_v3_ckpt135` | `cascade3_stage1_text_teacher_v44bal4_v3` | 135 | `completed` | — | — | — | — | — | — | 39/40 | 0.1803 | 0.1977 | — | — |
| `cascade3_base_frozen_chsp` | `cascade3_base_frozen` | 0 | `baseline` | — | — | — | — | — | — | 35/40 | 0.1057 | 0.1336 | — | 0/50 |
| `cascade3_stage1_text_teacher_v44bal7_v11_ckpt135` | `cascade3_stage1_text_teacher_v44bal7_v11` | 135 | `running` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v9_ckpt45` | `cascade3_stage1_text_teacher_v44bal7_v9` | 45 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v8_ckpt225` | `cascade3_stage1_text_teacher_v44bal7_v8` | 225 | `completed` | — | — | — | — | — | — | 34/40 | — | — | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v8_ckpt135` | `cascade3_stage1_text_teacher_v44bal7_v8` | 135 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v7_ckpt225` | `cascade3_stage1_text_teacher_v44bal7_v7` | 225 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v7_ckpt180` | `cascade3_stage1_text_teacher_v44bal7_v7` | 180 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `cascade3_stage1_text_teacher_v44bal7_v7_ckpt135` | `cascade3_stage1_text_teacher_v44bal7_v7` | 135 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `cascade3_c1a_final80` | `cascade3_c1a_attn_r8` | 80 | `completed` | — | — | — | — | — | — | — | — | — | — | 0/50 |

## Active / Paused Runs

| Run | Status | Host | Scope | r | LR | Steps | Notes |
|---|---|---|---|---:|---:|---:|---|
| `cascade3_stage1_text_teacher_v44bal7_v11` | `running` | `blackwell-npg4-uk7` | `attn_r64_mamba_inproj_r16` | 64 | 3.0e-5 | 225 | Codex-designed Cascade 3 Stage-1 v11 (#2384/#2386/#2424/#2465, non-preemptible 96GB npG4-uk7, 63.65 GiB peak, recipe full-JSON check hash ca0bf9e3): keeps v10 raw verbatim code (1,250/1,250, 0 fences) + prefix_ul (0.15/0.30), drops 200 indirect-evidence rows, restores v9 step2_ss (200/100) + W21 reasoning (754/629) + gold_rank0_prob=0.80, diversifies 72/3600 (2.00%) negatives (40 nearmiss twins + 16 incomplete_temporal + 16 incomplete_personal_agg, 0 overlap); ckpt45 GC 36/40 + L120 0.1860/0.2188/0.9833 + Wu25 45.40% (227/500, inv=0, _abs 17/30, FA 15.53%); ckpt90 GC 37/40 PASS + L120 0.2718/0.2489/0.9500 + Wu25 43.40% (217/500, inv=0, _abs 19/30, FA 13.83%). |

## Live Pareto Frontier (`model=cascade3_30b`, `commercial_only=true`)

**Reference Text-RAG Baseline (`cascade3_c1_clean_text_rag`):** `L120=0.1405`, `HP(none) F1=— / EM=— / hit=—`, `Wu25=32.00% (non-abs=—, _abs=83.3%, FA=50.00%)`

| Checkpoint | Tier | Gate | L120 (ΔRAG) | HP F1 (ΔRAG) | HP hit (ΔRAG) | Wu25 (ΔRAG) | Multi | `_abs` | FA |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| `cascade3_c1d_s2_facut_ckpt30` | `commercial_clean` | 38/40, S1:0 | 0.1476 (+0.71pp) | 0.2757 (—) | — (—) | 34.80% (+2.80pp) | 21.8% | 90.0% | 42.55% |

## Quarantined Research-Only Checkpoints (`research_only`)

| Checkpoint | Run | Step | Wu25 | FA | GenCap | L120 Sym | HP100 F1 |
|---|---|---:|---:|---:|---:|---:|---:|
| `cascade3_c1b_clean_final60` | `cascade3_c1b_clean_vjp` | 60 | — | — | 39/40 | 0.0990 | — |


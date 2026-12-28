# Cascade 3-30B-A3B (`cascade3_30b`) Leaderboard

- **Partition:** `db/cascade3/` + `ledger/cascade3/` (embedded MongrelDB + DataFusion SQL)
- **Counts:** `10` runs (`9` `commercial_clean`, `1` `research_only_squad2`), `17` checkpoints, `17` failure traces, `8` active retired-hypothesis guards

## Commercial-Clean Evaluated Checkpoints

| Checkpoint | Run | Step | Status | Wu25 | Non-Abs | _abs | FA | Multi | Temp | GenCap | L120 Sym | L120 Ans | HP500 F1 | Suite 1 |
|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `cascade3_c2a_w21_antifa_v2_ckpt90` | `cascade3_c2a_w21_antifa_v2` | 90 | `completed` | 47.20% | 45.96% | 66.67% | 15.32% | 37.59% | 35.34% | 38/40 | 0.2021 | 0.2023 | — | — |
| `cascade3_c2a_w21_antifa_v2_ckpt60` | `cascade3_c2a_w21_antifa_v2` | 60 | `completed` | 45.40% | 43.62% | 73.33% | 18.72% | 35.34% | 31.58% | 38/40 | 0.1606 | 0.1940 | — | — |
| `cascade3_stage1_text_teacher_v44bal4_v2_ckpt180` | `cascade3_stage1_text_teacher_v44bal4_v2` | 180 | `rejected_non_champion` | 45.20% | 47.45% | 10.00% | 0.21% | 33.08% | 36.09% | 35/40 | 0.1965 | 0.2195 | — | — |
| `cascade3_stage1_text_teacher_v44bal4_v2_ckpt135` | `cascade3_stage1_text_teacher_v44bal4_v2` | 135 | `rejected_non_champion` | 44.20% | 46.60% | 6.67% | 0.64% | 33.08% | 33.08% | 37/40 | 0.1988 | 0.2203 | — | — |
| `cascade3_stage1_text_teacher_v44bal4_v2_ckpt90` | `cascade3_stage1_text_teacher_v44bal4_v2` | 90 | `rejected_non_champion` | 43.00% | 45.53% | 3.33% | 0.21% | 30.83% | 31.58% | 36/40 | 0.1503 | 0.1971 | — | — |
| `cascade3_stage1_text_teacher_v44bal4_ckpt90` | `cascade3_stage1_text_teacher_v44bal4` | 90 | `rejected_non_champion` | 39.60% | 36.60% | 86.67% | 44.47% | 24.81% | 25.56% | 36/40 | 0.1557 | 0.1725 | — | — |
| `cascade3_stage1_text_teacher_v44bal4_ckpt60` | `cascade3_stage1_text_teacher_v44bal4` | 60 | `rejected_non_champion` | 38.68% | 35.82% | 83.33% | 44.26% | 24.81% | 22.56% | 36/40 | 0.1578 | 0.1720 | — | — |
| `cascade3_stage1_text_teacher_v44bal4_ckpt30` | `cascade3_stage1_text_teacher_v44bal4` | 30 | `rejected_non_champion` | 36.60% | 33.83% | 80.00% | 47.45% | 22.56% | 20.30% | 37/40 | 0.1531 | 0.1738 | — | — |
| `cascade3_c1d_s2_facut_ckpt30` | `cascade3_c1d_s2_facut` | 30 | `rejected_non_champion` | 34.80% | 31.28% | 90.00% | 42.55% | 21.80% | 20.30% | 38/40 | 0.1476 | 0.1668 | 0.2757 | 0/400 |
| `cascade3_c1c_clean_vjp_b10_ckpt60` | `cascade3_c1c_clean_vjp_b10` | 60 | `completed` | 34.20% | 30.85% | 86.67% | 48.51% | 23.31% | 18.05% | 37/40 | 0.1714 | 0.1685 | 0.2585 | — |
| `cascade3_stage1_text_teacher_v44bal4_v2_ckpt45` | `cascade3_stage1_text_teacher_v44bal4_v2` | 45 | `rejected_non_champion` | 33.40% | 35.53% | 0.00% | 0.43% | 18.80% | 20.30% | 33/40 | 0.1516 | 0.1880 | — | — |
| `cascade3_c1c_clean_vjp_b10_ckpt30` | `cascade3_c1c_clean_vjp_b10` | 30 | `completed` | 33.40% | 29.57% | 93.33% | 48.94% | 23.31% | 16.54% | 39/40 | 0.1394 | 0.1593 | 0.2455 | — |
| `cascade3_c1_clean_chsp_final60` | `cascade3_c1_clean_chsp` | 60 | `completed` | 32.60% | — | 90.00% | 50.00% | 21.80% | 18.10% | 38/40 | 0.1560 | 0.1633 | 0.2548 | — |
| `cascade3_c1_clean_rag_final60` | `cascade3_c1_clean_text_rag` | 60 | `baseline` | 32.00% | — | 83.33% | 50.00% | 18.10% | 14.30% | 38/40 | 0.1405 | 0.1560 | — | — |
| `cascade3_base_frozen_chsp` | `cascade3_base_frozen` | 0 | `baseline` | — | — | — | — | — | — | — | 0.1057 | 0.1336 | — | 0/50 |
| `cascade3_c1a_final80` | `cascade3_c1a_attn_r8` | 80 | `completed` | — | — | — | — | — | — | — | — | — | — | 0/50 |

## Live Pareto Frontier (`model=cascade3_30b`, `commercial_only=true`)

**Reference Text-RAG Baseline (`cascade3_c1_clean_text_rag`):** `L120=0.1405`, `HP(none) F1=— / EM=— / hit=—`, `Wu25=32.00% (non-abs=—, _abs=83.3%, FA=50.00%)`

| Checkpoint | Tier | Gate | L120 (ΔRAG) | HP F1 (ΔRAG) | HP hit (ΔRAG) | Wu25 (ΔRAG) | Multi | `_abs` | FA |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| `cascade3_c1d_s2_facut_ckpt30` | `commercial_clean` | 38/40, S1:0 | 0.1476 (+0.71pp) | 0.2757 (—) | — (—) | 34.80% (+2.80pp) | 21.8% | 90.0% | 42.55% |

## Quarantined Research-Only Checkpoints (`research_only_squad2`)

| Checkpoint | Run | Step | Wu25 | FA | GenCap | L120 Sym | HP100 F1 |
|---|---|---:|---:|---:|---:|---:|---:|
| `cascade3_c1b_clean_final60` | `cascade3_c1b_clean_vjp` | 60 | — | — | 39/40 | 0.0990 | — |


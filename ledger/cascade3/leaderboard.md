# Cascade 3-30B-A3B (`cascade3_30b`) Leaderboard

- **Partition:** `db/cascade3/` + `ledger/cascade3/` (embedded MongrelDB + DataFusion SQL)
- **Counts:** `8` runs (`7` `commercial_clean`, `1` `research_only_squad2`), `10` checkpoints, `14` failure traces, `6` active retired-hypothesis guards

## Commercial-Clean Evaluated Checkpoints

| Checkpoint | Run | Step | Status | Wu25 | Non-Abs | _abs | FA | Multi | Temp | GenCap | L120 Sym | L120 Ans | HP500 F1 | Suite 1 |
|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `cascade3_c2a_w21_antifa_v2_ckpt90` | `cascade3_c2a_w21_antifa_v2` | 90 | `running` | 47.20% | 45.96% | 66.67% | 15.32% | 37.59% | 35.34% | 38/40 | 0.2021 | 0.2023 | — | — |
| `cascade3_c1d_s2_facut_ckpt30` | `cascade3_c1d_s2_facut` | 30 | `rejected_non_champion` | 34.80% | 31.28% | 90.00% | 42.55% | 21.80% | 20.30% | 38/40 | 0.1476 | 0.1668 | 0.2757 | 0/400 |
| `cascade3_c1c_clean_vjp_b10_ckpt60` | `cascade3_c1c_clean_vjp_b10` | 60 | `completed` | 34.20% | 30.85% | 86.67% | 48.51% | 23.31% | 18.05% | 37/40 | 0.1714 | 0.1685 | 0.2585 | — |
| `cascade3_c1c_clean_vjp_b10_ckpt30` | `cascade3_c1c_clean_vjp_b10` | 30 | `completed` | 33.40% | 29.57% | 93.33% | 48.94% | 23.31% | 16.54% | 39/40 | 0.1394 | 0.1593 | 0.2455 | — |
| `cascade3_c1_clean_chsp_final60` | `cascade3_c1_clean_chsp` | 60 | `completed` | 32.60% | — | 90.00% | 50.00% | 21.80% | 18.10% | 38/40 | 0.1560 | 0.1633 | 0.2548 | — |
| `cascade3_c1_clean_rag_final60` | `cascade3_c1_clean_text_rag` | 60 | `baseline` | 32.00% | — | 83.33% | 50.00% | 18.10% | 14.30% | 38/40 | 0.1405 | 0.1560 | — | — |
| `cascade3_c2a_w21_antifa_v2_ckpt60` | `cascade3_c2a_w21_antifa_v2` | 60 | `running` | — | — | — | — | — | — | 38/40 | 0.1606 | 0.1940 | — | — |
| `cascade3_base_frozen_chsp` | `cascade3_base_frozen` | 0 | `baseline` | — | — | — | — | — | — | — | 0.1057 | 0.1336 | — | 0/50 |
| `cascade3_c1a_final80` | `cascade3_c1a_attn_r8` | 80 | `completed` | — | — | — | — | — | — | — | — | — | — | 0/50 |

## Active / Paused Runs

| Run | Status | Host | Scope | r | LR | Steps | Notes |
|---|---|---|---|---:|---:|---:|---|
| `cascade3_c2a_w21_antifa_v2` | `running` | `blackwell-pg4-3` | `attn_plus_mamba_inproj` | 8 | 1.0e-5 | 90 | Cascade 3 CHSP v2 90-step anti-FA v2 from C1C ckpt60 (12 pivoted refusal prefixes, max_abstain_frac=0.02): ckpt90 breakthrough 47.20% (236/500, inv=0, +12.4pp/+62 Qs over C1D 34.80%!), FA slashed 42.55%->15.32%, statistically indistinguishable from own RAG 49.00% (245/500, p=0.1354, non_abs p=0.3170) with -1.28pp lower FA, GenCap 38/40 (95.0%), Locked-120 0.2021/0.2023/0.9583 beating own RAG (0.1871/0.2021/0.9333); ckpt60 eval live. |

## Live Pareto Frontier (`model=cascade3_30b`, `commercial_only=true`)

**Reference Text-RAG Baseline (`cascade3_c1_clean_text_rag`):** `L120=0.1405`, `HP(none) F1=— / EM=— / hit=—`, `Wu25=32.00% (non-abs=—, _abs=83.3%, FA=50.00%)`

| Checkpoint | Tier | Gate | L120 (ΔRAG) | HP F1 (ΔRAG) | HP hit (ΔRAG) | Wu25 (ΔRAG) | Multi | `_abs` | FA |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| `cascade3_c1d_s2_facut_ckpt30` | `commercial_clean` | 38/40, S1:0 | 0.1476 (+0.71pp) | 0.2757 (—) | — (—) | 34.80% (+2.80pp) | 21.8% | 90.0% | 42.55% |

## Quarantined Research-Only Checkpoints (`research_only_squad2`)

| Checkpoint | Run | Step | Wu25 | FA | GenCap | L120 Sym | HP100 F1 |
|---|---|---:|---:|---:|---:|---:|---:|
| `cascade3_c1b_clean_final60` | `cascade3_c1b_clean_vjp` | 60 | — | — | 39/40 | 0.0990 | — |


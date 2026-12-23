# COCOMO II.2000 & COCOMO 81 Engineering Report — `IQ City Badminton Court`

- **Repository:** https://github.com/cyberia-org/iq-city-badminton-court
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/iq-city-badminton-court/cocomo.html
- **Reference: [Google Maps listing](https://maps.app.goo.gl/j2azEKoSSrWBnNF26?g_st=ac).**************
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 3 | 238 | 15 | 2 | **221** |
| Rust (`crates/*`) | 4 | 202 | 22 | 5 | **175** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 5 | 67 | 15 | 0 | **52** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **456** |
| **All Tracked Text Total** | **17** | — | — | — | **529** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 0.456$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.456 | 1.05 | 159.9 | 2.55 | 0.41 | **$11,846** | **10,06,871** |
| Basic COCOMO 81 — Semi-Detached | 0.456 | 1.24 | 189.2 | 2.70 | 0.46 | **$14,015** | **11,91,273** |
| COCOMO II.2000 — Nominal | 0.456 | 1.24 | 188.4 | 3.93 | 0.32 | **$13,955** | **11,86,206** |
| COCOMO II.2000 — Classical Calibrated | 0.456 | 0.61 | 92.7 | 3.16 | 0.19 | **$6,865** | **5,83,496** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.456 | 0.28 | 43.1 | 2.55 | 0.11 | **$3,195** | **2,71,616** |

### B. All Tracked Text ($K = 0.529$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.529 | 1.23 | 186.9 | 2.70 | 0.45 | **$13,844** | **11,76,763** |
| Basic COCOMO 81 — Semi-Detached | 0.529 | 1.47 | 223.5 | 2.86 | 0.51 | **$16,551** | **14,06,828** |
| COCOMO II.2000 — Nominal | 0.529 | 1.46 | 221.9 | 4.14 | 0.35 | **$16,431** | **13,96,628** |
| COCOMO II.2000 — Classical Calibrated | 0.529 | 0.71 | 107.9 | 3.31 | 0.21 | **$7,994** | **6,79,485** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.529 | 0.33 | 49.8 | 2.65 | 0.12 | **$3,686** | **3,13,335** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **456 SLOC** (`10` files) | **529 SLOC** (`17` files) |
| **COCOMO II.2000 — Nominal** | **1.24 PM** · 3.93 mo · **$13,955** (`11,86,206 INR`) | 1.46 PM · 4.14 mo · **$16,431** (`13,96,628 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **0.61 PM** · 3.16 mo · **$6,865** (`5,83,496 INR`) | 0.71 PM · 3.31 mo · **$7,994** (`6,79,485 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.28 PM** · 2.55 mo · **$3,195** (`2,71,616 INR`) | 0.33 PM · 2.65 mo · **$3,686** (`3,13,335 INR`) |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **5** attributed AI session(s) and enriched via `gh` for `cyberia-org/iq-city-badminton-court`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/iq-city-badminton-court`](https://github.com/cyberia-org/iq-city-badminton-court) (Public, `37 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **5** |
| **Deduplicated Brain Data** | **0.24 MB** (`241.7 KB`) |
| **Raw Brain On-Disk Footprint** | 0.63 MB (`647.6 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **10,589** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.53 KB/SLOC` (`23.2 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `6.53x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$3,195** (`2,71,616 INR`, `0.28 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.28% share)** | **$1** (`83 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 107.9 KB | 0.11 MB | 44.6% |
| Steps, Tasks & Messages | 38.3 KB | 0.04 MB | 15.8% |
| Scratch Scripts (`scratch/`) | 31.9 KB | 0.03 MB | 13.2% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 63.6 KB | 0.06 MB | 26.3% |

<!-- END_BRAIN_DATA_ADDENDUM -->

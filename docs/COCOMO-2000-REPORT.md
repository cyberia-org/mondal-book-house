# COCOMO II.2000 & COCOMO 81 Engineering Report — Mondal Book House (`cyberia-org/mondal-book-house`)

- **Repository**: `https://github.com/cyberia-org/mondal-book-house`
- **Live Site**: `https://cyberia-org.github.io/mondal-book-house/`
- **Stack**: Pure Rust + WebAssembly (`wasm-bindgen`), Responsive HTML5/CSS3, Self-Hosted 16:9 Editorial Bookstore Illustration
- **Cost Rate**: `$11,250 / Person-Month` (`85 INR = 1 USD`, `152 Hours / PM`)

## Executive Summary

| Executive Metric | Code & Configs Only (`842 SLOC`) | All Tracked Text (`874 SLOC`) |
| :--- | ---: | ---: |
| **Codebase Size** | **842 SLOC** (10 files) | **874 SLOC** (13 files) |
| **COCOMO II.2000 — Nominal** | `2.43 PM` · `4.87 mo` · **$27,376** (`23,26,936 INR`) | `2.54 PM` · `4.93 mo` · **$28,522** (`24,24,370 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | `1.15 PM` · `3.84 mo` · **$12,930** (`10,99,012 INR`) | `1.20 PM` · `3.89 mo` · **$13,471** (`11,45,030 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | `0.52 PM` · `2.98 mo` · **$5,815** (`4,94,241 INR`) | `0.54 PM` · `3.01 mo` · **$6,058** (`5,14,936 INR`) |

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | SLOC |
| :--- | ---: | ---: |
| Web Frontend (`web/index.html`, `web/styles.css`, `web/app.js`) | 3 | **537** |
| Rust (`crates/bookhouse-core`, `crates/bookhouse-wasm`) | 2 | **227** |
| Manifests & CI/CD (`Cargo.toml`, `crates/*/Cargo.toml`, `.github/workflows/*`) | 5 | **78** |
| Markdown & Metadata (`README.md`, `.gitignore`, `LICENSE`) | 3 | **32** |
| **Code, Configs & Build Subtotal** | **10** | **842** |
| **All Tracked Text Total** | **13** | **874** |

## 2. COCOMO II.2000 & COCOMO 81 Estimates — Code & Configs (`K = 0.842 KSLOC`)

| Model | KSLOC | Effort (PM) | Hours (`@152h`) | Schedule (mo) | Team | Cost (USD) | Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.842 | 2.00 | 304.5 | 3.26 | 0.62 | **$22,539** | **19,15,845** |
| Basic COCOMO 81 — Semi-Detached | 0.842 | 2.47 | 376.1 | 3.43 | 0.72 | **$27,837** | **23,66,150** |
| COCOMO II.2000 — Nominal | 0.842 | 2.43 | 369.9 | 4.87 | 0.50 | **$27,376** | **23,26,936** |
| COCOMO II.2000 — Classical Calibrated | 0.842 | 1.15 | 174.7 | 3.84 | 0.30 | **$12,930** | **10,99,012** |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.842** | **0.52** | **78.6** | **2.98** | **0.17** | **$5,815** | **4,94,241** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates — All Tracked Text (`K = 0.874 KSLOC`)

| Model | KSLOC | Effort (PM) | Hours (`@152h`) | Schedule (mo) | Team | Cost (USD) | Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.874 | 2.08 | 316.7 | 3.30 | 0.63 | **$23,440** | **19,92,369** |
| Basic COCOMO 81 — Semi-Detached | 0.874 | 2.58 | 392.2 | 3.48 | 0.74 | **$29,025** | **24,67,093** |
| COCOMO II.2000 — Nominal | 0.874 | 2.54 | 385.4 | 4.93 | 0.51 | **$28,522** | **24,24,370** |
| COCOMO II.2000 — Classical Calibrated | 0.874 | 1.20 | 182.0 | 3.89 | 0.31 | **$13,471** | **11,45,030** |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.874** | **0.54** | **81.9** | **3.01** | **0.18** | **$6,058** | **5,14,936** |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **3** attributed AI session(s) and enriched via `gh` for `cyberia-org/mondal-book-house`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/mondal-book-house`](https://github.com/cyberia-org/mondal-book-house) (Public, `1,426 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **3** |
| **Deduplicated Brain Data** | **2.88 MB** (`2,947.2 KB`) |
| **Raw Brain On-Disk Footprint** | 3.73 MB (`3,821.2 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **19,135** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `3.49 KB/SLOC` (`22.7 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `2.07x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$5,778** (`4,91,163 INR`, `0.51 PM`) |
| **Brain-Weighted Pro LLM Allocation (3.38% share)** | **$12** (`1,015 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 171.6 KB | 0.17 MB | 5.8% |
| Steps, Tasks & Messages | 108.2 KB | 0.11 MB | 3.7% |
| Scratch Scripts (`scratch/`) | 894.1 KB | 0.87 MB | 30.3% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 1,773.3 KB | 1.73 MB | 60.2% |

<!-- END_BRAIN_DATA_ADDENDUM -->

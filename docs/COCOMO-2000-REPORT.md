# COCOMO II (2000) Report: IQ City Badminton Court

**Model:** COCOMO II.2000 Post-Architecture, nominal scale factors. Reference: [Google Maps listing](https://maps.app.goo.gl/j2azEKoSSrWBnNF26?g_st=ac).

## 1. Size (non-blank lines, measured)
| Module | Language | SLOC |
|---|---|---:|
| `crates/badminton-core` (6 unit tests) | Rust | 143 |
| `crates/badminton-wasm` | Rust | 17 |
| `web/` (`index.html`, `styles.css`, `app.js`) | HTML/CSS/JS | 210 |
| Cargo manifests and CI/CD workflows | TOML/YAML | 80 |
| **Total** | | **450 (0.450 KSLOC)** |

## 2. Scale Factors
Sum of SF = 18.97, so E = 0.91 + 0.01 x 18.97 = **1.0997**.

## 3. Effort & Schedule
- A = 2.94, C = 3.67, EAF = 0.92 (strong tooling, no runtime dependencies).
- Effort = 2.94 x 0.450^1.0997 x 0.92 = **1.12 person-months**.
- SE = 0.28 + 0.2 x (E - 0.91) = 0.3179. Schedule = 3.67 x 1.12^0.3179 = **3.81 months** (nominal).
- Average staffing = 0.30 FTE.

## 4. Summary
0.450 KSLOC, about 1.12 PM and 3.8 months nominal. Delivered in one AI-assisted sprint. COCOMO calibrates for far larger systems, so the figures are indicative only.

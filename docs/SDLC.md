# SDLC: IQ City Badminton Court

Model: Iterative Agile delivery within structured engineering phases.

| Phase | Activities | Output |
|---|---|---|
| Requirements | Extract Maps listing details, define Rust + WASM + GitHub Pages scope | [SDD](SDD.md) |
| Design | Core/WASM/web split, BWF 21-point scoreboard, inline SVG court art | [SDD](SDD.md), [GDD](GDD.md) |
| Implementation | `badminton-core` with TDD, `badminton-wasm` bindings, static `web/` | `crates/`, `web/` |
| Testing | `cargo fmt`, `cargo clippy`, `cargo test`, `wasm32` check, headless Chromium verification | CI results |
| Deployment | GitHub Actions `wasm-pack` build + publish to `gh-pages` | Live site |
| Maintenance | Add verified court hours, lighting schedule, and resident booking notes | [Agile Sprints](AGILE-SPRINTS.md) |

# IQ City Badminton Court

Landing page and Rust + WASM 21-point BWF rally scoreboard for **Badminton Court** – H89M+GPM Kids play Area, MD Block Rd, West Bengal 713205 (Durgapur).
[Google Maps](https://maps.app.goo.gl/j2azEKoSSrWBnNF26?g_st=ac)

Stack: Rust workspace (`badminton-core` logic + tests, `badminton-wasm` bindings) + static `web/`, deployed to `gh-pages` by GitHub Actions.

> Name, category, address, plus code, and rating come from the Google Maps listing. Court & gear tips are **sample community content**.

```bash
cargo test --workspace
wasm-pack build crates/badminton-wasm --release --target web --out-dir ../../web/pkg
python3 -m http.server -d web
```

Docs: [SDD](docs/SDD.md) · [GDD](docs/GDD.md) · [SDLC](docs/SDLC.md) · [Agile Sprints](docs/AGILE-SPRINTS.md) · [COCOMO II](docs/COCOMO-2000-REPORT.md)

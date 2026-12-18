# Software Design Document (SDD): IQ City Badminton Court

## 1. Purpose and Scope
A single-page, mobile-first landing page and 21-point BWF rally scoreboard for **Badminton Court**, located at H89M+GPM Kids play Area, MD Block Rd, West Bengal 713205 (Durgapur).

## 2. Data Sources
| Data | Source |
|---|---|
| Name (Badminton Court), category (Badminton court), address (H89M+GPM Kids play Area, MD Block Rd, West Bengal 713205), plus code (H89M+GPM), rating (5.0) | Google Maps listing |
| Hero court diagram | Inline SVG (the photo on the Maps pin was an unrelated store interior and was omitted) |
| Court & gear tips | **Sample community content** |

## 3. Architecture
```
web/ (HTML+CSS+JS) --imports--> web/pkg (wasm-bindgen) --calls--> badminton-wasm --uses--> badminton-core
```
- **badminton-core**: pure Rust, zero dependencies. Holds listing constants, `TIPS`, `by_category`, `match_status` (BWF 21-point rally scoring with deuce and cap at 30), `tips_json`, and 6 unit tests.
- **badminton-wasm**: thin `#[wasm_bindgen]` wrappers (`tips_json`, `match_status`, `address`, `plus_code`) with `wasm-opt = false` for `wasm-pack` compatibility.
- **web/**: static page. `app.js` loads WASM and falls back to JS if WASM is not built locally.
- **CI/CD**: `ci.yml` validates formatting, clippy, unit tests, and `wasm32-unknown-unknown`; `pages.yml` builds WASM via `wasm-pack` and deploys `./web` to `gh-pages`.

## 4. UI Design
Sections: hero (inline SVG court diagram, rating, directions CTA), 21-point BWF rally scoreboard, court & gear guide (category tabs), location (address, plus code, Google Maps button), and project docs.

## 5. Quality Attributes
Mobile-friendly, court-green dark theme, accessible tab roles, zero third-party runtime dependencies.

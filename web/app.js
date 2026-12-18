const FALLBACK = [
  { id: 1, name: "Non-Marking Court Shoes", category: "Gear", note: "Wear clean-sole court shoes to preserve surface grip." },
  { id: 2, name: "Nylon & Feather Shuttles", category: "Gear", note: "Nylon shuttles hold up well for outdoor evening rallies." },
  { id: 3, name: "Rotation During Peak Hours", category: "Court Etiquette", note: "Play single 21-point sets when other residents are waiting." },
  { id: 4, name: "Shared Kids Play Area Safety", category: "Court Etiquette", note: "Keep extra rackets and bags clear of the adjacent play zone." },
  { id: 5, name: "Evening & Early Morning Light", category: "Play Tips", note: "Calm morning breeze and cooler evening hours suit long rallies." },
  { id: 6, name: "Hydration & Warm-Up", category: "Play Tips", note: "Bring water and stretch ankles and shoulders before singles play." },
];

let wasm = null;
try {
  wasm = await import("./pkg/badminton_wasm.js");
  await wasm.default();
} catch (e) {
  console.info("WASM unavailable, using fallback", e.message);
  wasm = null;
}

const getTips = (c) =>
  wasm
    ? JSON.parse(wasm.tips_json(c))
    : FALLBACK.filter((t) => c === "All" || t.category === c);

function fallbackStatus(a, b) {
  const maxS = Math.max(a, b);
  const diff = Math.abs(a - b);
  if ((maxS >= 21 && diff >= 2) || maxS >= 30) return a > b ? "Team A Wins" : "Team B Wins";
  if (a >= 20 && a === b) return "Deuce";
  if ((a >= 20 && a > b) || (b >= 20 && b > a)) return "Game Point";
  return "In Progress";
}

const getStatus = (a, b) => (wasm ? wasm.match_status(a, b) : fallbackStatus(a, b));

let scoreA = 0;
let scoreB = 0;
const scoreAEl = document.getElementById("score-a");
const scoreBEl = document.getElementById("score-b");
const statusEl = document.getElementById("status");

function updateScore() {
  if (scoreAEl) scoreAEl.textContent = String(scoreA);
  if (scoreBEl) scoreBEl.textContent = String(scoreB);
  if (statusEl) statusEl.textContent = getStatus(scoreA, scoreB);
}

const isFinished = () => {
  const st = getStatus(scoreA, scoreB);
  return st === "Team A Wins" || st === "Team B Wins";
};

document.getElementById("add-a")?.addEventListener("click", () => {
  if (!isFinished()) {
    scoreA += 1;
    updateScore();
  }
});
document.getElementById("add-b")?.addEventListener("click", () => {
  if (!isFinished()) {
    scoreB += 1;
    updateScore();
  }
});
document.getElementById("reset-score")?.addEventListener("click", () => {
  scoreA = 0;
  scoreB = 0;
  updateScore();
});

const cats = ["All", "Court Etiquette", "Gear", "Play Tips"];
let cur = "All";
const tabs = document.getElementById("tabs");
const list = document.getElementById("items");

function renderGuide() {
  if (!tabs || !list) return;
  tabs.replaceChildren(
    ...cats.map((c) => {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = c;
      b.setAttribute("role", "tab");
      b.setAttribute("aria-selected", String(c === cur));
      b.onclick = () => {
        cur = c;
        renderGuide();
      };
      return b;
    })
  );
  list.replaceChildren(
    ...getTips(cur).map((t) => {
      const li = document.createElement("li");
      const info = document.createElement("div");
      info.className = "item-info";
      const title = document.createElement("strong");
      title.textContent = t.name;
      const meta = document.createElement("span");
      meta.className = "item-meta";
      meta.textContent = `${t.category} · ${t.note}`;
      info.append(title, meta);
      li.append(info);
      return li;
    })
  );
}

updateScore();
renderGuide();

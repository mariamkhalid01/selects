// A small version of Sweep to try in the browser.
const shots = [
  ["terminal", "A terminal window with one failing test"],
  ["map", "A walking route on a map"],
  ["clay", "The homepage of a pottery studio"],
  ["pass", "A boarding pass to Lisbon"],
];
const table = document.querySelector(".table");
const stack = table.querySelector(".stack");
const keys = table.querySelector(".keys");
const LOOP = '<svg viewBox="0 0 100 100" preserveAspectRatio="none"><mask id="m" maskUnits="userSpaceOnUse" x="-10" y="-10" width="120" height="120"><path class="pen" pathLength="1" d="M27 9C45 2 80 2 92 14 101 26 101 74 92 87 80 99 22 99 9 88-1 74-1 28 7 14 16 4 40 0 68 3" fill="none" stroke="#fff" stroke-width="16"/></mask><g mask="url(#m)"><use href="#loop" class="loop" width="100" height="100"/></g></svg>';
const CROSS = '<svg class="cross" viewBox="0 0 100 100" preserveAspectRatio="none"><path class="pen" pathLength="1" vector-effect="non-scaling-stroke" d="M9 12C34 34 66 65 92 90"/><path class="pen" pathLength="1" vector-effect="non-scaling-stroke" d="M90 9C66 36 35 64 10 91"/></svg>';
let at = 0, kept = 0, busy = false;

function deal() {
  busy = false;
  if (at < shots.length) {
    const [name, alt] = shots[at];
    stack.innerHTML = `<div class="shot"><img src="img/try-${name}.webp" alt="${alt}"></div>`;
    keys.style.visibility = "";
    return;
  }
  const gone = shots.length - kept;
  const line = kept === 0 ? "All four gone. Ruthless." : gone === 0 ? "You kept all four. It happens." : `You kept ${kept} and let go of ${gone}.`;
  stack.innerHTML = `<div class="result"><strong>${line}</strong><button>Deal them again</button></div>`;
  keys.style.visibility = "hidden";
  stack.querySelector("button").onclick = () => { at = kept = 0; deal(); table.focus({ preventScroll: true }); };
}
function decide(keep) {
  const shot = stack.querySelector(".shot");
  if (busy || !shot) return;
  busy = true;
  shot.insertAdjacentHTML("beforeend", keep ? LOOP : CROSS);
  if (!keep) shot.classList.add("gone");
  kept += keep ? 1 : 0;
  at++;
  setTimeout(deal, 800);
}
keys.onclick = (e) => { const b = e.target.closest("button"); if (b) decide(b.dataset.do === "k"); };
table.onkeydown = (e) => {
  if (e.metaKey || e.ctrlKey || e.altKey) return;
  const k = e.key.toLowerCase();
  if (k === "k" || k === "x") { e.preventDefault(); decide(k === "k"); }
};
deal();

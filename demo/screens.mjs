// Fictional screens used to test Selects and to photograph it for the website.
// No real people or companies.
const base = `*{margin:0;box-sizing:border-box}body{font:15px/1.45 Inter,sans-serif;color:#1e2126;-webkit-font-smoothing:antialiased;overflow:hidden}h1,h2,h3{letter-spacing:-.02em}`;
const page = (css, html) => `<style>${base}${css}</style>${html}`;
const bar = (title, bg = "#eceef1", fg = "#555") => `<div style="height:40px;background:${bg};color:${fg};display:flex;align-items:center;gap:8px;padding:0 14px;font-size:13px;font-weight:600"><i style="width:12px;height:12px;border-radius:6px;background:#f0655a"></i><i style="width:12px;height:12px;border-radius:6px;background:#f3bd4e"></i><i style="width:12px;height:12px;border-radius:6px;background:#5fc454"></i><span style="flex:1;text-align:center;margin-right:52px">${title}</span></div>`;

const chart = (highlight) => page(`body{background:#fff;padding:36px 40px}.bars{display:flex;gap:14px;align-items:flex-end;height:270px;margin-top:26px;border-bottom:1px solid #d9dce1}.bars i{flex:1;background:#b9cdf0;border-radius:5px 5px 0 0}.bars i.h{background:#2b62d9}.l{display:flex;gap:14px;font-size:12px;color:#777;margin-top:8px}.l span{flex:1;text-align:center}`,
  `<h2>Weekly orders</h2><p style="color:#666;margin-top:4px">Up 18% since October${highlight ? ". Best week so far: 12 to 18 December" : ""}</p><div class="bars">${[38, 44, 41, 52, 49, 60, 58, 71, 69, 84, 97, 88].map((h, i) => `<i class="${highlight && i === 10 ? "h" : ""}" style="height:${h}%"></i>`).join("")}</div><div class="l">${["4 Oct", "11", "18", "25", "1 Nov", "8", "15", "22", "29", "6 Dec", "12", "19"].map((d) => `<span>${d}</span>`).join("")}</div>`);

const code = page(`body{background:#1f2430;color:#cbd2e0;font:15px/1.7 "DejaVu Sans Mono",monospace}pre{padding:20px 26px}.k{color:#ffb16b}.f{color:#ffd580}.s{color:#b8e07a}.c{color:#6b7488}.n{color:#5b6478;display:inline-block;width:32px}`,
  bar("rate_limit.rs", "#191d27", "#8a93a6") + `<pre><span class="n">12</span><span class="k">pub fn</span> <span class="f">allow</span>(&<span class="k">mut</span> self, now: Instant) -> bool {
<span class="n">13</span>    <span class="c">// Refill first, then spend.</span>
<span class="n">14</span>    <span class="k">let</span> gained = now.<span class="f">duration_since</span>(self.last)
<span class="n">15</span>        .<span class="f">as_secs_f64</span>() * self.rate;
<span class="n">16</span>    self.tokens = (self.tokens + gained).<span class="f">min</span>(self.burst);
<span class="n">17</span>    self.last = now;
<span class="n">18</span>    <span class="k">if</span> self.tokens < <span class="s">1.0</span> { <span class="k">return</span> false; }
<span class="n">19</span>    self.tokens -= <span class="s">1.0</span>;
<span class="n">20</span>    true
<span class="n">21</span>}</pre>`);

const palette = (cs, name) => page(`body{background:#f6f3ee;padding:34px}.g{display:grid;grid-template-columns:repeat(5,1fr);height:290px;border-radius:14px;overflow:hidden}.g i{display:flex;align-items:flex-end;padding:14px;font:600 13px Inter}`,
  `<h2 style="margin-bottom:18px">${name}</h2><div class="g">${cs.map(([c, f]) => `<i style="background:${c};color:${f}">${c}</i>`).join("")}</div>`);

const chat = (msgs, title, accent) => page(`body{background:#fff}.m{max-width:74%;padding:10px 15px;border-radius:18px;margin:5px 0;background:#eceef1;width:fit-content}.me{margin-left:auto;background:${accent};color:#fff}.w{padding:20px 22px}`,
  bar(title) + `<div class="w">${msgs.map(([me, t]) => `<div class="m ${me ? "me" : ""}">${t}</div>`).join("")}</div>`);

const map = page(`body{background:#e9efe4}svg{position:absolute;inset:0}.c{position:absolute;left:28px;top:28px;background:#fff;border-radius:14px;padding:18px 22px;box-shadow:0 6px 24px rgba(0,0,0,.16)}`,
  `<svg viewBox="0 0 900 600" width="900" height="600" fill="none"><path d="M-10 430C160 380 250 470 420 440S700 330 910 360V610H-10Z" fill="#a9d3e6"/><path d="M560 40h190v150H560z" fill="#c8e0b4"/><g stroke="#fff" stroke-width="14"><path d="M-10 130 910 210M120-10 200 430M380-10 430 450M640-10 700 350M-10 300 910 290"/></g><g stroke="#fff" stroke-width="7"><path d="M260-10 300 420M520-10 560 400M-10 220 910 130M800-10 830 360"/></g><path d="M170 266 195 298 414 296 398 166 672 190" stroke="#2f6fe4" stroke-width="9" stroke-linecap="round" stroke-linejoin="round"/><circle cx="170" cy="266" r="11" fill="#fff" stroke="#2f6fe4" stroke-width="6"/><path d="M672 190c-22-30-26-40-26-52a26 26 0 0 1 52 0c0 12-4 22-26 52Z" fill="#e5472d"/><circle cx="672" cy="138" r="9" fill="#fff"/></svg><div class="c"><h3>14 min on foot</h3><p style="color:#666;margin-top:2px">1.1 km to Harbour Hall</p></div>`);

const receipt = page(`body{background:#dfe1e5;display:grid;place-items:center;height:100vh}.r{background:#fff;width:330px;padding:28px;font:14px/1.7 "DejaVu Sans Mono",monospace;box-shadow:0 8px 30px rgba(0,0,0,.14)}.l{display:flex;justify-content:space-between}hr{border:0;border-top:1.5px dashed #aaa;margin:12px 0}`,
  `<div class="r"><h3 style="text-align:center">Fig & Barley</h3><p style="text-align:center;color:#777">Invoice 20481<br>29 December 2026</p><hr><div class="l"><span>Flat white x2</span><span>7.60</span></div><div class="l"><span>Almond bun</span><span>3.90</span></div><div class="l"><span>Lentil soup</span><span>8.50</span></div><hr><div class="l"><b>Total</b><b>20.00</b></div><p style="text-align:center;margin-top:14px;color:#777">Thank you</p></div>`);

const ticket = page(`body{background:#12355b;display:grid;place-items:center;height:100vh}.t{background:#fff;width:720px;border-radius:18px;padding:28px 34px}.a{display:flex;justify-content:space-between;align-items:center}.b{font-size:58px;font-weight:700;letter-spacing:-.04em}.s{color:#778;font-size:13px}`,
  `<div class="t"><div class="a"><b>Boarding pass</b><span class="s">Northwind Air NW 418</span></div><div class="a" style="margin:18px 0"><div><div class="b">CAI</div><span class="s">Cairo 08:15</span></div><div style="flex:1;border-top:3px dotted #b8c3d0;margin:0 30px"></div><div><div class="b">LIS</div><span class="s">Lisbon 12:40</span></div></div><div class="a" style="border-top:1px solid #e3e7ec;padding-top:18px"><div><span class="s">Gate</span><h2>B22</h2></div><div><span class="s">Seat</span><h2>14A</h2></div><div><span class="s">Boards</span><h2>07:35</h2></div><div><span class="s">Date</span><h2>9 Jan</h2></div></div></div>`);

const error = page(`body{background:#c9ced6;display:grid;place-items:center;height:100vh}.d{width:440px;background:#f7f8f9;border-radius:14px;padding:26px;box-shadow:0 18px 60px rgba(0,0,0,.3)}button{height:32px;padding:0 16px;border:0;border-radius:7px;font:500 14px Inter;background:#e2e5e9}`,
  `<div class="d"><h3>The export couldn’t be finished</h3><p style="color:#555;margin:8px 0 20px">The disk “Archive” is full. Free up 2.4 GB and try again. (Error 28)</p><div style="text-align:right"><button>Cancel</button> <button style="background:#2f6fe4;color:#fff">Try again</button></div></div>`);

const site = (hue, title, sub, cta) => page(`body{background:hsl(${hue} 55% 94%);display:flex;height:100vh}.l{flex:1;padding:70px 56px}.p{width:42%;background:hsl(${hue} 48% 42%);position:relative;overflow:hidden}.p i{position:absolute;border-radius:50%;background:hsl(${hue + 28} 70% 72%)}h1{font-size:46px;line-height:1.06}a{display:inline-block;margin-top:26px;background:hsl(${hue} 48% 32%);color:#fff;padding:12px 22px;border-radius:9px;font-weight:600}`,
  `<div class="l"><h1>${title}</h1><p style="margin-top:16px;font-size:18px;color:#444;max-width:22em">${sub}</p><a>${cta}</a></div><div class="p"><i style="width:360px;height:360px;left:60px;top:90px"></i><i style="width:170px;height:170px;left:-40px;top:380px;background:hsl(${hue - 30} 70% 86%)"></i></div>`);

const table = page(`body{background:#fff}table{width:100%;border-collapse:collapse;font-size:14px}td,th{padding:11px 16px;border:1px solid #e4e7eb;text-align:left}th{background:#f2f5f1;font-weight:600}.g{color:#1f7a45}`,
  bar("Budget 2027", "#e6efe7", "#3c5a45") + `<table><tr><th>Item</th><th>Planned</th><th>Actual</th><th>Left</th></tr>${[["Rent", "9,600", "9,600", "0"], ["Travel", "2,400", "1,850", "550"], ["Equipment", "1,800", "1,240", "560"], ["Software", "600", "312", "288"], ["Courses", "900", "450", "450"], ["Savings", "4,000", "4,300", "+300"]].map((r) => `<tr>${r.map((c, i) => `<td class="${i === 3 ? "g" : ""}">${c}</td>`).join("")}</tr>`).join("")}</table>`);

const recipe = page(`body{background:#fffaf2;padding:40px 46px}ol{padding-left:22px;margin-top:14px}li{margin:9px 0;font-size:16px}.i{float:right;width:240px;background:#fbe6c8;border-radius:14px;padding:18px 22px;margin-left:30px;line-height:1.9}`,
  `<div class="i"><b>For four</b><br>300 g red lentils<br>2 onions<br>1 tbsp cumin<br>1 lemon<br>1.2 l stock</div><h1>Red lentil soup</h1><p style="color:#806a4a;margin-top:6px">35 minutes</p><ol><li>Soften the onions slowly in olive oil.</li><li>Add cumin and stir for a minute.</li><li>Add lentils and stock, then simmer for 25 minutes.</li><li>Blend, and finish with lemon.</li></ol>`);

const calendar = page(`body{background:#fff}.g{display:grid;grid-template-columns:repeat(5,1fr);height:480px}.g>div{border-right:1px solid #e7e9ed;position:relative;padding:12px}.e{position:absolute;left:6px;right:6px;border-radius:7px;padding:7px 9px;font-size:13px;font-weight:600}`,
  bar("January 2027") + `<div class="g">${["Mon 4", "Tue 5", "Wed 6", "Thu 7", "Fri 8"].map((d, i) => `<div><b>${d}</b>${[[["Kick-off", 60, 90, "#dbe7ff", "#234a9a"]], [["Design review", 130, 100, "#ffe1d6", "#8d3218"], ["Gym", 330, 60, "#e4f3df", "#2c6424"]], [["Dentist", 90, 60, "#f1e4ff", "#5b2c91"]], [["Workshop", 60, 230, "#dbe7ff", "#234a9a"]], [["Lunch with Sam", 200, 80, "#fff0c9", "#7a5a00"]]][i].map(([t, y, h, b, f]) => `<div class="e" style="top:${y}px;height:${h}px;background:${b};color:${f}">${t}</div>`).join("")}</div>`).join("")}</div>`);

const terminal = page(`body{background:#fbfbfa;font:15px/1.75 "DejaVu Sans Mono",monospace;color:#2a2d33}pre{padding:18px 24px}.g{color:#25814a}.r{color:#c2371b}`,
  bar("zsh") + `<pre>$ npm test

 <span class="g">PASS</span>  cart totals include tax
 <span class="g">PASS</span>  empty cart shows a hint
 <span class="r">FAIL</span>  coupon expires at midnight

   Expected: 2026-12-31T23:59:59Z
   Received: 2027-01-01T00:00:00Z

Tests: 1 failed, 27 passed
Time:  3.2 s</pre>`);

const wire = page(`body{background:#f3f3f5;display:flex;gap:26px;padding:34px;height:100vh}.s{flex:1;background:#fff;border-radius:26px;box-shadow:0 2px 14px rgba(0,0,0,.1);padding:22px;display:flex;flex-direction:column;gap:12px}.b{background:#e6e8ec;border-radius:8px}`,
  [[120, 16, 16, 60], [44, 44, 44, 44, 44], [180, 20, 40]].map((s, k) => `<div class="s"><b>${["Home", "List", "Detail"][k]}</b>${s.map((h) => `<div class="b" style="height:${h}px"></div>`).join("")}<div style="flex:1"></div><div class="b" style="height:42px;background:#e5472d"></div></div>`).join(""));

const music = page(`body{background:#241a33;color:#fff;display:flex;gap:30px;padding:34px;align-items:center;height:100vh}.c{width:210px;height:210px;border-radius:12px;background:conic-gradient(from 40deg,#ff8a5c,#ffd36e,#6ed3c2,#7a6cf0,#ff8a5c);flex:none}.p{height:5px;border-radius:3px;background:#5d4d78;margin:20px 0 8px}.p i{display:block;width:62%;height:5px;border-radius:3px;background:#fff}`,
  `<div class="c"></div><div style="flex:1"><h2>Slow Tide</h2><p style="color:#b9a9d6">The Paper Lanterns</p><div class="p"><i></i></div><p style="display:flex;justify-content:space-between;font-size:13px;color:#b9a9d6"><span>2:41</span><span>4:20</span></p></div>`);

const weather = page(`body{background:linear-gradient(#4f8fd0,#a9d0ee);color:#fff;padding:34px;height:100vh}.d{display:flex;justify-content:space-between;margin-top:34px;text-align:center}`,
  `<h2>Alexandria</h2><div style="font-size:92px;font-weight:300;letter-spacing:-.05em;line-height:1.1">19°</div><p>Clear until evening</p><div class="d">${[["Fri", 20], ["Sat", 18], ["Sun", 17], ["Mon", 19], ["Tue", 21]].map(([d, t]) => `<div>${d}<h3 style="margin-top:6px">${t}°</h3></div>`).join("")}</div>`);

const D = 864e5, H = 36e5;
const talk = [[0, "Did you see the new office?"], [1, "Not yet, send me the address"], [0, "12 Harbour Street, third floor. The door code is on the invite."], [1, "Perfect, see you at 10"]];
export const screens = [
  { name: "Weekly orders, highlighted", app: "Numbers", w: 900, h: 460, ago: 0.4 * H, html: chart(true) },
  { name: "Weekly orders", app: "Numbers", w: 900, h: 460, ago: 0.45 * H, html: chart(false) },
  { name: null, app: "Terminal", w: 720, h: 470, ago: 0.9 * H, html: terminal },
  { name: null, app: "Messages", w: 520, h: 470, ago: 1.6 * H, html: chat(talk, "Sam", "#2f7cf0") },
  { name: "Harbour Hall route", app: "Maps", w: 900, h: 600, ago: 2.2 * H, html: map, tags: ["travel"], keep: 1 },
  { name: "Rate limiter", app: "Code", w: 820, h: 420, ago: 1.1 * D, html: code, tags: ["work"], keep: 1, star: 1 },
  { name: null, app: "Finder", w: 760, h: 460, ago: 1.2 * D, html: error },
  { name: "Lunch receipt", app: "Mail", w: 460, h: 560, ago: 2.1 * D, html: receipt, tags: ["receipts"], keep: 1 },
  { name: "Boarding pass to Lisbon", app: "Mail", w: 860, h: 420, ago: 2.3 * D, html: ticket, tags: ["travel"], keep: 1, star: 1 },
  { name: null, app: "Music", w: 640, h: 290, ago: 3.2 * D, html: music, keep: 1 },
  { name: "Clay studio homepage", app: "Safari", w: 1180, h: 680, ago: 4.1 * D, html: site(18, "Clay, wheel, quiet.", "Evening pottery classes for people who have never touched clay before.", "Find a class"), tags: ["inspiration"], keep: 1, star: 1 },
  { name: "Garden planner", app: "Safari", w: 1180, h: 680, ago: 4.2 * D, html: site(128, "Plant it at the right time.", "A calendar that knows your soil, your sun and your last frost.", "Plan a bed"), tags: ["inspiration"], keep: 1 },
  { name: "Warm palette", app: "Safari", w: 820, h: 420, ago: 5.3 * D, html: palette([["#7A2E1D", "#fff"], ["#C8553D", "#fff"], ["#F28F3B", "#3b1a00"], ["#FFD5C2", "#5a2a18"], ["#588B8B", "#fff"]], "Terracotta afternoon"), tags: ["inspiration"], keep: 1 },
  { name: "Budget 2027", app: "Numbers", w: 860, h: 356, ago: 9 * D, html: table, tags: ["receipts"], keep: 1 },
  { name: "Red lentil soup", app: "Safari", w: 900, h: 480, ago: 11 * D, html: recipe, tags: ["recipes"], keep: 1 },
  { name: "First week of January", app: "Calendar", w: 960, h: 520, ago: 12 * D, html: calendar, tags: ["work"], keep: 1 },
  { name: "App wireframes", app: "Sketch", w: 900, h: 560, ago: 13 * D, html: wire, tags: ["work"], keep: 1 },
  { name: "Weather in Alexandria", app: "Weather", w: 480, h: 420, ago: 18 * D, html: weather, tags: ["travel"], keep: 1 },
  { name: "Sea palette", app: "Safari", w: 820, h: 420, ago: 33 * D, html: palette([["#0B3954", "#fff"], ["#087E8B", "#fff"], ["#BFD7EA", "#0b3954"], ["#FF5A5F", "#fff"], ["#F7F3E3", "#444"]], "Low tide"), tags: ["inspiration"], keep: 1 },
  { name: "Sleep tracker idea", app: "Safari", w: 1180, h: 680, ago: 36 * D, html: site(262, "Sleep, without the score.", "Notice your nights instead of grading them.", "Start tonight"), tags: ["inspiration"], keep: 1 },
  { name: "Trip plans with Noor", app: "Messages", w: 520, h: 420, ago: 41 * D, html: chat([[1, "Museum on Saturday?"], [0, "Yes. Tickets are cheaper before noon"], [0, "I can book for 10:30"], [1, "Book it"]], "Noor", "#2c9c6a"), tags: ["travel"], keep: 1 },
];

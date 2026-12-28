// The cursor review page's comparison views. Reads window.CURSORS (data.js, written by
// fetch.mjs): per set, a sprite per scale and, per kind, each frame's place, size and hot spot.
{
  const D = window.CURSORS;
  const $ = (s) => document.querySelector(s);
  const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
  const reduce = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const state = { mag: 1, hot: false, anim: !reduce, kind: "default", scales: ["1x", "2x"] };

  if (!D || !D.sets.length) {
    const h = document.getElementById("hero");
    if (h) h.innerHTML = `<p class="note">The cursor images are not in this copy of the page.</p>`;
    for (const id of ["compare", "bykind", "try"]) {
      const el = document.getElementById(id + "-body");
      if (el) el.innerHTML = `<p class="note">The cursor images are not here: this copy of the page was built without them. Rebuild it with its fetch script, which downloads each set at its pinned version.</p>`;
    }
  } else {
    // The page's groups, in order; our set sits directly beside the reference rows.
    const GROUPS = [["shortlist", "First round's shortlist"], ["added", "Added in the second round"],
      ["imitation", "Imitations of Apple's design"], ["ours", "Ours: a draft drawn for this review"], ["reference", "Reference: not ours to ship"]];
    const groupOf = (s) => (s.apple || s.vendor ? "reference" : s.group ?? "added");
    const ordered = GROUPS.flatMap(([g]) => D.sets.filter((s) => groupOf(s) === g && !s.demo));
    const mac = D.sets.find((s) => s.apple);
    const groupHead = (s, i, list) => (i === 0 || groupOf(list[i - 1]) !== groupOf(s)
      ? `<h3 class="group">${esc(GROUPS.find(([g]) => g === groupOf(s))[1])}</h3>` : "");
    const sprites = {};
    const load = (src) => sprites[src] ??= new Promise((ok, no) => { const i = new Image(); i.onload = () => ok(i); i.onerror = () => no(new Error(src)); i.src = src; });

    // One cursor drawn from its set's sprite: its point size is w / scale, magnified by `mag`.
    const cell = (set, kind, label, mag, frame = 0) => {
      const k = set.kinds[kind];
      const sc = k?.scales[label];
      if (!sc) return `<span class="miss" title="not in this set">–</span>`;
      const f = sc.frames[frame % sc.frames.length], s = sc.scale * 1;
      const z = mag / s;
      const hot = state.hot ? `<i class="hot" style="left:${(f.hot[0] + 0.5) * z}px;top:${(f.hot[1] + 0.5) * z}px"></i>` : "";
      return `<span class="cur" data-set="${esc(set.id)}" data-kind="${esc(kind)}" data-label="${label}" style="width:${f.w * z}px;height:${f.h * z}px;background-image:url('${esc(set.sprites[label])}');background-position:${-f.x * z}px 0;background-size:auto ${sizeOf(set, label) * z}px">${hot}</span>`;
    };
    // The sprite's height, for background-size; known once loaded, so taken from the data.
    const heights = {};
    const sizeOf = (set, label) => heights[set.id + label] ??= Math.max(1, ...Object.values(set.kinds).flatMap((k) => (k.scales[label]?.frames ?? []).map((f) => f.h)));

    const setHead = (s) => `<div class="sethead"><b>${esc(s.name)}</b> <span>${esc(s.version)}</span>${s.apple
      ? ` <em class="flag apple">Apple's artwork, read from macOS for comparison only: not ours to ship</em>`
      : s.vendor === "windows" ? ` <em class="flag apple">Microsoft's artwork, for comparison only: not ours to ship</em>`
      : ` ${s.licenceUrl ? `<a href="${esc(s.licenceUrl)}">${esc(s.licence)}</a>` : `<span>${esc(s.licence)}</span>`}${s.flag ? ` <em class="flag">${esc(s.flag)}</em>` : ""}`}</div>`;

    const sizeNote = (s, label) => {
      const k = s.kinds.default?.scales[label];
      return k && !s.apple ? `${label} · ${k.nominal} px` : label;
    };

    function compare() {
      const sets = ordered;
      const head = `<div class="row headrow"><div class="lab"></div>${D.kinds.map((k) => `<div class="k">${esc(k)}</div>`).join("")}</div>`;
      const rows = sets.map((s, i) => {
        const lines = state.scales.flatMap((label) => ["light", "dark"].map((tone) =>
          `<div class="row ${tone}"><div class="lab">${sizeNote(s, label)} · ${tone}</div>${D.kinds.map((k) => `<div class="c">${cell(s, k, label, state.mag)}</div>`).join("")}</div>`));
        const miss = D.kinds.filter((k) => !s.kinds[k]);
        const same = D.kinds.filter((k) => s.kinds[k]?.same);
        return `${groupHead(s, i, sets)}<div class="set">${setHead(s)}<div class="scroll"><div class="grid">${head}${lines.join("")}</div></div><p class="note">${miss.length ? `Missing: ${miss.map(esc).join(", ")}.` : "Every kind is present."}${
          (() => { const o = D.kinds.filter((k) => s.kinds[k]?.older); return o.length ? ` Found only under an older name: ${o.map((k) => `${esc(k)} (${esc(s.kinds[k].name)})`).join(", ")}.` : ""; })()}${
          same.length ? ` Same picture as another kind: ${same.map((k) => `${esc(k)} = ${esc(s.kinds[k].same)}`).join(", ")}.` : ""}${
          s.apple ? " AppKit has no public cursor for the kinds missing here." : ""}${s.missingNote && s.vendor ? ` ${esc(s.missingNote)}` : ""}${
          s.vendor === "windows" ? " Windows's rows show the 32, 48 and 64 px images of each file, the ones Windows uses at 100%, 150% and 200%; its 100% cursor is a 32 px box, larger than the 24 px box of the other sets." : ""}</p></div>`;
      });
      $("#compare-body").innerHTML = rows.join("");
    }

    function bykind() {
      const sets = ordered;
      $("#kinds").innerHTML = D.kinds.map((k) => `<button type="button" class="${k === state.kind ? "on" : ""}" data-k="${esc(k)}">${esc(k)}</button>`).join("");
      const m = Math.max(state.mag, 2);
      $("#bykind-body").innerHTML = `<div class="scroll"><table class="col"><thead><tr><th>Set</th>${["1x", "2x"].flatMap((l) => [`<th>${l} on light</th>`, `<th>${l} on dark</th>`]).join("")}</tr></thead><tbody>${sets.map((s, i) =>
        `<tr${i && groupOf(sets[i - 1]) !== groupOf(s) ? ' class="gstart"' : ""}><th>${esc(s.name)}${s.apple ? " (Apple's)" : s.vendor === "windows" ? " (Microsoft's)" : ""}${s.kinds[state.kind]?.older ? `<br><small>as ${esc(s.kinds[state.kind].name)}</small>` : ""}</th>${["1x", "2x"].flatMap((l) => ["light", "dark"].map((t) => `<td class="${t}">${cell(s, state.kind, l, m)}</td>`)).join("")}</tr>`).join("")}</tbody></table></div><p class="note">Drawn at ${m}× here so shapes can be compared; the switch above sets the magnification.</p>`;
    }

    // Cursor images for CSS, cut from the sprites: data: URLs made in the page at run time.
    const urls = {};
    async function cursorUrl(set, kind, label, frame) {
      const key = `${set.id}/${kind}/${label}/${frame}`;
      if (urls[key]) return urls[key];
      const sc = set.kinds[kind]?.scales[label];
      if (!sc) return null;
      const f = sc.frames[frame % sc.frames.length];
      const img = await load(set.sprites[label]);
      const c = document.createElement("canvas");
      c.width = f.w; c.height = f.h;
      c.getContext("2d").drawImage(img, f.x, 0, f.w, f.h, 0, 0, f.w, f.h);
      return (urls[key] = { url: c.toDataURL("image/png"), hot: f.hot, scale: sc.scale });
    }
    async function cursorCss(set, kind, frame) {
      const a = await cursorUrl(set, kind, "1x", frame), b = await cursorUrl(set, kind, "2x", frame);
      if (!a) return "not-allowed";
      const hx = a.hot[0], hy = a.hot[1];
      const plain = `url("${a.url}") ${hx} ${hy}, auto`;
      if (!b) return [plain];
      return [
        `image-set(url("${a.url}") 1x, url("${b.url}") 2x) ${hx} ${hy}, auto`,
        `-webkit-image-set(url("${a.url}") 1x, url("${b.url}") 2x) ${hx} ${hy}, auto`,
        plain,
      ];
    }
    function applyCursor(el, options) {
      for (const v of [].concat(options)) {
        el.style.cursor = "";
        el.style.cursor = v;
        if (el.style.cursor) return v;
      }
      return null;
    }

    function tryit() {
      const sets = ordered;
      $("#try-body").innerHTML = sets.map((s, i) => `${groupHead(s, i, sets)}<div class="set">${setHead(s)}<div class="pad" data-i="${i}">${D.kinds.map((k) =>
        `<div class="zone${s.kinds[k] ? "" : " none"}" data-k="${esc(k)}">${esc(k)}</div>`).join("")}</div></div>`).join("");
      let timer = 0;
      for (const pad of document.querySelectorAll("#try-body .pad")) {
        const set = sets[+pad.dataset.i];
        pad.addEventListener("pointerover", async (e) => {
          const z = e.target.closest(".zone");
          if (!z || !set.kinds[z.dataset.k]) return;
          clearInterval(timer);
          const sc = set.kinds[z.dataset.k].scales["1x"];
          let frame = 0;
          const used = applyCursor(z, await cursorCss(set, z.dataset.k, 0));
          z.title = used ? "" : "This browser refused the image as a cursor";
          if (sc.frames.length > 1 && state.anim) {
            // CSS cursors do not animate: step through the frames while the pointer is here.
            timer = setInterval(async () => {
              frame++;
              applyCursor(z, await cursorCss(set, z.dataset.k, frame));
            }, Math.max(16, sc.frames[0].delay || 30));
          }
        });
        pad.addEventListener("pointerout", () => clearInterval(timer));
      }
    }

    // Animated kinds step through their frames in the drawn views too.
    let tick = 0;
    function animate() {
      if (!state.anim) return;
      tick++;
      for (const el of document.querySelectorAll(".cur")) {
        const set = D.sets.find((s) => s.id === el.dataset.set);
        const sc = set.kinds[el.dataset.kind].scales[el.dataset.label];
        if (sc.frames.length < 2) continue;
        const z = (+el.style.width.replace("px", "")) / sc.frames[0].w;
        const f = sc.frames[tick % sc.frames.length];
        el.style.backgroundPosition = `${-f.x * z}px 0`;
      }
    }
    setInterval(animate, 40);

    // The first picture: the arrow, the hand and the spinner of every set, side by side, from
    // their 2x images at their point size, on light and dark.
    function hero() {
      const ks = [["default", "Arrow"], ["pointer", "Hand"], ["wait", "Spinner"]];
      const sets = ordered;
      const heads = sets.map((s, i) => `<th class="${i && groupOf(sets[i - 1]) !== groupOf(s) ? "gs" : ""}">${esc(s.short ?? s.name)}</th>`).join("");
      $("#hero").innerHTML = ["light", "dark"].map((t) => `<div class="scroll lineup ${t}"><table><thead><tr><th></th>${heads}</tr></thead><tbody>${ks.map(([k, name]) =>
        `<tr><th>${name}</th>${sets.map((s, i) => `<td class="${i && groupOf(sets[i - 1]) !== groupOf(s) ? "gs" : ""}">${cell(s, k, "2x", 1)}</td>`).join("")}</tr>`).join("")}</tbody></table></div>`).join("");
    }
    // Our set: every kind it draws so far, which of them are drawn by hand, and its busy cursors
    // in three accents.
    function ours() {
      const el = $("#ours-body");
      if (!el) return;
      const s = D.sets.find((x) => x.group === "ours" && !x.demo);
      if (!s) { el.innerHTML = `<p class="note">Our set is not in this copy of the page.</p>`; return; }
      const first = ["default", "pointer", "grab", "grabbing", "text", "crosshair", "ew-resize", "ns-resize", "nwse-resize", "nesw-resize", "copy", "not-allowed", "progress", "alias", "help", "context-menu", "wait", "cell", "vertical-text", "move", "all-scroll", "all-resize", "zoom-in", "zoom-out", "dnd-ask"];
      const ks = [...first, ...D.kinds.filter((k) => !first.includes(k))].filter((k) => s.kinds[k]);
      const strip = (t, label, mag, what) => `<div class="scroll"><div class="strip ${t}"><span class="sc lab rowlab">${what}</span>${ks.map((k) => `<span class="sc">${cell(s, k, label, mag)}</span>`).join("")}</div></div>`;
      const demos = [s, ...D.sets.filter((x) => x.demo && x.id.startsWith(s.id + "-"))];
      const drawn = ks.filter((k) => s.kinds[k].drawn);
      el.innerHTML = `<div class="set"><div class="sethead"><b>${esc(s.name)}</b> <span>${esc(s.licence)}</span></div>`
        + `<div class="scroll"><div class="strip names"><span class="sc lab rowlab"></span>${ks.map((k) => `<span class="sc lab">${esc(k)}</span>`).join("")}</div></div>`
        + ["light", "dark"].map((t) => strip(t, "2x", 2, "enlarged")).join("")
        + ["light", "dark"].flatMap((t) => [strip(t, "1x", 1, "true size, 1x"), strip(t, "2x", 1, "true size, 2x")]).join("")
        + `<p class="note">${drawn.length ? `Drawn by hand: ${drawn.map(esc).join(", ")}. ` : ""}${ks.length - drawn.length ? `Generated from the grid's rules: ${ks.filter((k) => !s.kinds[k].drawn).map(esc).join(", ")}.` : ""}</p>`
        + `<div class="accents">${demos.map((x) => `<div class="acc"><span class="sw" style="background:${esc(x.accentValue)}"></span><span>${esc(x.accentValue)}${x === s ? " (the theme's accent)" : ""}</span>${["copy", "progress", "wait"].filter((k) => x.kinds[k]).map((k) => `<span class="sc light">${cell(x, k, "2x", 2)}</span><span class="sc dark">${cell(x, k, "2x", 2)}</span>`).join("")}</div>`).join("")}</div></div>`;
    }
    const draw = () => { hero(); compare(); bykind(); ours(); };
    document.addEventListener("click", (e) => {
      const b = e.target.closest("button");
      if (!b) return;
      if (b.dataset.k) { state.kind = b.dataset.k; bykind(); }
      if (b.dataset.mag) { state.mag = +b.dataset.mag; for (const x of document.querySelectorAll("[data-mag]")) x.classList.toggle("on", x === b); draw(); }
    });
    $("#hot").addEventListener("change", (e) => { state.hot = e.target.checked; draw(); });
    $("#anim").checked = state.anim;
    $("#anim").addEventListener("change", (e) => { state.anim = e.target.checked; });
    $("#s15").addEventListener("change", (e) => { state.scales = e.target.checked ? ["1x", "1.5x", "2x"] : ["1x", "2x"]; compare(); });
    draw();
    tryit();
    if (!mac) for (const el of document.querySelectorAll(".apple-only")) el.hidden = true;
    else $("#apple-note").hidden = false;
    if (D.sets.some((s) => s.vendor === "windows")) { $("#windows-note").hidden = false; for (const el of document.querySelectorAll(".windows-only")) el.hidden = false; }
  }

  // macOS's live cursors: CSS keywords, which the browser on a Mac takes from the system.
  const KINDS = D?.kinds ?? ["default", "context-menu", "help", "pointer", "progress", "wait", "cell", "crosshair", "text",
    "vertical-text", "alias", "copy", "move", "no-drop", "not-allowed", "grab", "grabbing", "all-scroll", "col-resize",
    "row-resize", "n-resize", "e-resize", "s-resize", "w-resize", "ne-resize", "nw-resize", "se-resize", "sw-resize",
    "ew-resize", "ns-resize", "nesw-resize", "nwse-resize", "zoom-in", "zoom-out"];
  const live = $("#live");
  if (live) live.innerHTML = KINDS.filter((k) => !["dnd-ask", "all-resize"].includes(k)).map((k) => `<div class="zone" style="cursor:${esc(k)}">${esc(k)}</div>`).join("");
}

// How often the windows of an app draw, and what each frame waits for (T1377): starts
// packages/components/test/perf/framePace.tsx once for each of VARIANTS, in the session it is started in, and
// prints one table for each. tests/bench/frame_pace.sh builds it, starts it here and packs it for a machine
// with no checkout.
//
//   node frame_pace.mjs OUT [VARIANT ...]     in a folder that has app.mjs, package.json and kit-react.mjs;
//                                             OUT is made, and gets every raw line
//
//   KIT_ADDON            the native module as it is shipped
//   KIT_ADDON_LOGGED     one built with the feature `frame-profile`, for the time a frame waits for the card
//   KIT_ADDON_OTHER      another one built so, to compare with it: the variant `other`, just after `logged`
//
// What it reads, for each window (T: the screen's refresh):
//   drawn     frames the window gave to the desktop, a second (wl_surface.commit with a buffer)
//   shown     those that came to the screen, a second, and the refreshes between two, as a middle and a worst;
//             a window that only moves does not ask the desktop when its frames are shown: `not asked`
//   to screen from a frame given to the desktop to the refresh that shows it, ms
//   app       from a frame on the screen, as the app hears of it, to the next one given, ms
//   callback  from a frame given to the desktop's word that the next may be drawn, ms
//   then      from that word to the next frame given, ms
//   buffer    from a frame given to its buffer free again, ms, and how many buffers the window had
//   extra     commits with no buffer, a second: nothing to show, and a pass of the desktop all the same
// and from the frame log, where the module has it: the time a frame waits for a picture to draw in (acquire)
// and is held as it is handed over (present), ms. The desktop's own passes are read from its control socket,
// where it is on: frames drawn, passes that found nothing to draw, and the time a frame took to draw.
import { spawn } from "node:child_process";
import { closeSync, existsSync, mkdirSync, openSync, readFileSync, writeFileSync } from "node:fs";
import { connect } from "node:net";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const SHIPPED = process.env.KIT_ADDON, LOGGED = process.env.KIT_ADDON_LOGGED, OTHER = process.env.KIT_ADDON_OTHER;
const TOO_LONG_MS = 40_000;
const TRACED = { WAYLAND_DEBUG: "client" };
/** What runs, in order: each one or more programs at once, with what is set for each. */
const VARIANTS = {
  "as-it-is": [{}],
  "as-it-is-traced": [TRACED],
  logged: [{ ...TRACED, log: true }],
  other: [{ ...TRACED, log: true }],
  mailbox: [{ ...TRACED, log: true, RUNE_PRESENT_MODE: "mailbox" }],
  fifo: [{ ...TRACED, log: true, RUNE_PRESENT_MODE: "fifo" }],
  immediate: [{ ...TRACED, log: true, RUNE_PRESENT_MODE: "immediate" }],
  processor: [{ ...TRACED, log: true, RUNE_CPU_FIRST: "only" }],
  gl: [{ ...TRACED, log: true, RUNE_GPU_BACKEND: "gl" }],
  "two-programs": [
    { ...TRACED, PACE_STEPS: "one-asked,one-moves", PACE_MS: "2000" },
    { ...TRACED, PACE_STEPS: "beside-moves", PACE_MS: "6000" },
  ],
};

const out = resolve(process.argv[2] ?? "frame-pace");
mkdirSync(out, { recursive: true });
const pause = ms => new Promise(done => setTimeout(done, ms));
const round = (v, digits = 1) => (v === undefined || Number.isNaN(v) ? "-" : v.toFixed(digits));
const sorted = list => [...list].sort((a, b) => a - b);
const middle = list => sorted(list)[Math.floor(list.length / 2)];
const worst = list => sorted(list).at(-1);
const now = () => Number(process.hrtime.bigint()) / 1e6;

// ------------------------------------------------------------------ the desktop

const socket = join(process.env.XDG_RUNTIME_DIR ?? "", `${process.env.WAYLAND_DISPLAY ?? ""}.control`);

/** One question to the desktop's control socket; undefined where it is off. */
function ask(cmd) {
  if (!existsSync(socket)) return Promise.resolve(undefined);
  return new Promise(done => {
    let text = "";
    const s = connect(socket, () => s.write(`${JSON.stringify({ cmd })}\n`));
    const end = v => (s.destroy(), done(v));
    s.setTimeout(1000, () => end(undefined));
    s.on("error", () => end(undefined));
    s.on("data", d => {
      text += d;
      if (text.endsWith("\n")) end(JSON.parse(text));
    });
  });
}

/** The desktop's passes, read four times a second until `stop.now`. */
async function passes(stop) {
  const seen = [];
  while (!stop.now) {
    const at = now();
    const answer = await ask("frames");
    if (!answer?.ok) return seen;
    const { drawn, empty, flips, recent } = answer.frames;
    seen.push({ at, uptime: answer.uptime_ms, drawn, empty, flips, recent });
    await pause(250);
  }
  return seen;
}

function desktopIn(seen, from, to) {
  const inside = seen.filter(s => s.at >= from && s.at <= to);
  if (inside.length < 2) return undefined;
  const [a, b] = [inside[0], inside.at(-1)], seconds = (b.at - a.at) / 1000;
  // Each frame once: [ms since the desktop's start, µs to draw].
  const drawn = new Map(inside.flatMap(s => s.recent.filter(([at]) => at + s.at - s.uptime >= from).map(([at, us]) => [at, us / 1000])));
  return { drawn: (b.drawn - a.drawn) / seconds, empty: (b.empty - a.empty) / seconds, flips: (b.flips - a.flips) / seconds, took: [...drawn.values()] };
}

// ------------------------------------------------------------------ what a program said

/** The lines of the client library's trace as events, and the app's own marks among them. */
function read(path) {
  const events = [];
  for (const line of readFileSync(path, "utf8").split("\n")) {
    const mark = /PACE (\{.*\})/.exec(line);
    if (mark) {
      events.push({ mark: JSON.parse(mark[1]) });
      continue;
    }
    const m = /^\[\s*([\d:.]+)\]\s*(?:\{.*?\}\s*)?(discarded )?\s*(-> )?([a-z0-9_]+)[@#](\d+)\.([a-z0-9_]+)\((.*)\)/.exec(line);
    if (!m) continue;
    // Milliseconds, or a time of day.
    const at = m[1].includes(":") ? m[1].split(":").reduce((sum, part) => sum * 60 + Number(part), 0) * 1000 : Number(m[1]);
    events.push({ at, isSent: !!m[3], type: m[4], id: m[5], name: m[6], args: m[7] });
  }
  return events;
}

/** The steps of a program: for each, its windows with their frames. */
function steps(events) {
  const titles = new Map(), roles = new Map(), tops = new Map(); // toplevel -> title, xdg_surface -> surface, surface -> title
  const news = args => /new id [a-z0-9_]+[@#](\d+)/.exec(args)?.[1];
  const named = args => /[@#](\d+)/.exec(args)?.[1];
  const all = [];
  const waiting = new Map(); // surface -> what goes with its next commit
  const callbacks = new Map(), feedbacks = new Map(), heard = new Map(), called = new Map(), buffers = new Map();
  let step;
  const windowOf = surface => {
    const title = tops.get(surface);
    if (!title || !step) return undefined;
    return (step.windows[title] ??= { commits: [], extra: 0 });
  };
  for (const e of events) {
    if (e.mark) {
      if (e.mark.what === "begins") all.push((step = { ...e.mark, windows: {} })), heard.clear(), called.clear();
      else if (step) Object.assign(step, { ends_ns: e.mark.monotonic_ns, cpu_ms: e.mark.cpu_ms, between: e.mark.between }), (step = undefined);
      continue;
    }
    const at = `${e.type}.${e.name}`;
    const next = id => waiting.get(id) ?? waiting.set(id, {}).get(id);
    if (at === "xdg_wm_base.get_xdg_surface") roles.set(news(e.args), /wl_surface[@#](\d+)/.exec(e.args)?.[1]);
    else if (at === "xdg_surface.get_toplevel") titles.set(news(e.args), roles.get(e.id));
    else if (at === "xdg_toplevel.set_title") tops.set(titles.get(e.id), /"(.*)"/.exec(e.args)?.[1]);
    else if (at === "wl_surface.destroy") tops.delete(e.id);
    else if (at === "wl_surface.attach") next(e.id).buffer = /^wl_buffer[@#](\d+)/.exec(e.args)?.[1];
    else if (at === "wl_surface.frame") (next(e.id).callbacks ??= []).push(news(e.args));
    else if (at === "wp_presentation.feedback") (next(e.id = /wl_surface[@#](\d+)/.exec(e.args)?.[1]).feedbacks ??= []).push(news(e.args));
    else if (at === "wl_surface.commit" && e.isSent) {
      const with_ = waiting.get(e.id) ?? {};
      waiting.delete(e.id);
      const w = windowOf(e.id);
      const commit = { at: e.at, surface: e.id };
      if (with_.buffer) buffers.set(with_.buffer, commit);
      if (w && with_.buffer) {
        for (const [when, key] of [[heard, "afterShown"], [called, "afterCall"]]) {
          if (when.has(e.id)) commit[key] = e.at - when.get(e.id);
          when.delete(e.id);
        }
        commit.buffer = with_.buffer;
        w.commits.push(commit);
      } else if (w) w.extra++;
      for (const id of with_.callbacks ?? []) callbacks.set(id, commit);
      for (const id of with_.feedbacks ?? []) feedbacks.set(id, commit);
    } else if (at === "wl_callback.done" && callbacks.has(e.id)) {
      const commit = callbacks.get(e.id);
      commit.calledAfter ??= e.at - commit.at;
      called.set(commit.surface, e.at);
      callbacks.delete(e.id);
    } else if (at === "wl_buffer.release" && buffers.has(e.id)) {
      buffers.get(e.id).releasedAfter = e.at - buffers.get(e.id).at;
      buffers.delete(e.id);
    } else if (at === "wp_presentation_feedback.presented" && feedbacks.has(e.id)) {
      const commit = feedbacks.get(e.id), [hi, lo, ns, refresh] = e.args.split(",").map(v => Number(v));
      feedbacks.delete(e.id);
      Object.assign(commit, { shown: (hi * 2 ** 32 + lo) * 1000 + ns / 1e6, heardAt: e.at, refresh: refresh / 1e6 });
      heard.set(commit.surface, e.at);
    } else if (at === "wp_presentation_feedback.discarded") feedbacks.delete(e.id);
  }
  // The trace's clock and the screen's are two: the least time from a refresh to the word of it is the
  // difference between them, and the socket's few microseconds.
  const shown = all.flatMap(s => Object.values(s.windows).flatMap(w => w.commits)).filter(c => c.shown !== undefined);
  const apart = Math.min(...shown.map(c => c.heardAt - c.shown));
  for (const c of shown) c.toScreen = c.shown + apart - c.at;
  return all;
}

/** The frame log's lines in a time, by window: the number of nodes tells the windows apart. */
function frameLog(path, from, to) {
  if (!existsSync(path)) return [];
  const by = new Map();
  for (const line of readFileSync(path, "utf8").split("\n").filter(Boolean)) {
    let f;
    try {
      f = JSON.parse(line);
    } catch {
      continue; // The last one, cut.
    }
    if (f.t < from || f.t > to) continue;
    (by.get(f.nodes) ?? by.set(f.nodes, []).get(f.nodes)).push(f);
  }
  return [...by].sort(([a], [b]) => b - a);
}

const pair = list => (list.length ? `${round(middle(list))}/${round(worst(list))}` : "-");

function table(name, program, stderr, log, seen) {
  const lines = [];
  for (const s of steps(read(stderr))) {
    const seconds = ((s.ends_ns ?? NaN) - s.monotonic_ns) / 1e9;
    const between = s.between?.length ? `asked: every ${pair(s.between)} ms` : "";
    lines.push(`  ${s.step.padEnd(22)} processor ${round((s.cpu_ms ?? NaN) / 10 / seconds, 0)} %  ${between}`);
    for (const [title, w] of Object.entries(s.windows)) {
      const c = w.commits, shown = c.filter(f => f.shown !== undefined);
      const refresh = shown[0]?.refresh || 1000 / 60;
      const gaps = shown.slice(1).map((f, i) => (f.shown - shown[i].shown) / refresh);
      const each = key => c.map(f => f[key]).filter(v => v !== undefined);
      lines.push(
        `    ${title.padEnd(8)} drawn ${round(c.length / seconds).padStart(5)}/s  shown ${shown.length ? `${round(shown.length / seconds)}/s every ${pair(gaps)} T, to screen ${pair(each("toScreen"))}, app ${pair(each("afterShown"))}` : "not asked"}`
        + `  callback ${pair(each("calledAfter"))}  then ${pair(each("afterCall"))}  buffer ${pair(each("releasedAfter"))} of ${new Set(c.map(f => f.buffer)).size}  extra ${round(w.extra / seconds)}/s`,
      );
    }
    for (const [nodes, f] of frameLog(log, s.monotonic_ns, s.ends_ns)) {
      const ms = key => pair(f.map(l => l[key] / 1e6));
      lines.push(`    ${`log ${nodes}`.padEnd(8)} ${round(f.length / seconds).padStart(5)}/s  acquire ${ms("acquire")}  build ${ms("build")}  submit ${ms("submit")}  present ${ms("present")}  total ${ms("total")}`);
    }
    const desktop = desktopIn(seen, s.monotonic_ns / 1e6, s.ends_ns / 1e6);
    if (desktop) lines.push(`    desktop  drawn ${round(desktop.drawn)}/s  flips ${round(desktop.flips)}/s  nothing to draw ${round(desktop.empty)}/s  drawing took ${pair(desktop.took)}`);
  }
  const on = /the window is drawn on: (?!pending)(.*)/.exec(readFileSync(stderr, "utf8"))?.[1];
  return [`${name}${program ? `, program ${program + 1}` : ""}: drawn on ${on ?? "?"}`, ...(lines.length ? lines : ["  it did not run: its last lines are", ...readFileSync(stderr, "utf8").trim().split("\n").slice(-5).map(l => `  | ${l.slice(0, 300)}`)])];
}

// ------------------------------------------------------------------ the runs

async function run(name) {
  const programs = VARIANTS[name];
  if (programs.some(p => p.log && !(name === "other" ? OTHER : LOGGED))) return [`${name}: not run, there is no such module`];
  const stop = { now: false };
  // Not beside the run that nothing is to disturb.
  const passing = programs[0].WAYLAND_DEBUG ? passes(stop) : Promise.resolve([]);
  const ran = programs.map(({ log, ...env }, i) => {
    const stderr = join(out, `${name}-${i + 1}.trace`), frames = join(out, `${name}-${i + 1}.frames`);
    const fd = openSync(stderr, "w");
    const child = spawn(process.execPath, [join(HERE, "kit-react.mjs"), "start", "--bundle", "app.mjs"], {
      cwd: HERE, stdio: ["ignore", fd, fd],
      env: { ...process.env, KIT_NEW_INSTANCE: "1", ...env, KIT_ADDON: log ? (name === "other" ? OTHER : LOGGED) : SHIPPED, ...(log && { RUNE_FRAME_LOG: frames }) },
    });
    const timer = setTimeout(() => child.kill("SIGKILL"), TOO_LONG_MS);
    return new Promise(done => child.on("exit", (code, signal) => (clearTimeout(timer), closeSync(fd), done({ stderr, frames, code: code ?? signal }))));
  });
  const ended = await Promise.all(ran);
  stop.now = true;
  const seen = await passing;
  writeFileSync(join(out, `${name}.desktop.json`), JSON.stringify(seen));
  return ended.flatMap(({ stderr, frames, code }, i) => [...table(name, i, stderr, frames, seen), ...(code === 0 ? [] : [`  ended with ${code}`])]);
}

const text = [];
const say = lines => (text.push(...lines), console.log(lines.join("\n")));
const info = await ask("info");
say([`the desktop: ${info ? JSON.stringify({ backend: info.backend, renderer: info.renderer, output: info.output, dmabuf: info.dmabuf }) : "its control socket is off"}`, "of two numbers with a stroke, the first is the middle one, the second the worst", ""]);
for (const name of process.argv.length > 3 ? process.argv.slice(3) : Object.keys(VARIANTS)) {
  say([...(await run(name)), ""]);
  await pause(300);
}
writeFileSync(join(out, "frame-pace.txt"), `${text.join("\n")}\n`);

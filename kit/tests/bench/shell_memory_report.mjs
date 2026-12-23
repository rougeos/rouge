// Adds up what shell_memory_lab.sh copied from /proc (T323): node shell_memory_report.mjs FOLDER
// COMPOSITOR_PID LABEL OUT, which writes OUT.json and OUT.txt and prints the second.
//
// The desktop is the compositor and every process it started, theirs included. Our apps that run
// beside it are told apart by the `--app` they were started with; the rest of the person's processes are
// one sum, with no names. For each, in MB:
//   shared out   the proportional set size: a page that several processes use is divided among them,
//                so these add up to what the machine spends
//   its own      what the process wrote itself (private dirty), which nothing can share
//   swapped      its share of what is in swap, in none of the others
//   card         the graphics card's own memory, where Nvidia's tool tells it; in none of the others
import fs from "node:fs";

const [folder, compositor, label, out] = process.argv.slice(2);
const read = (path) => { try { return fs.readFileSync(path, "utf8"); } catch { return ""; } };

const DRIVER = /\/(dri|vulkan|nvidia)\/|\/lib(GL|EGL|GLX|GLES|OpenGL|gbm|drm|glapi|LLVM|vulkan|nvidia|gallium|spirv|SPIRV)|_dri\.so|nvidia|mesa/i;
const KINDS = {
  "Node": (p) => /\/node$|\/libicu/.test(p),
  "our module": (p) => p.endsWith(".node"),
  "driver's memory": (p) => /^\/dev\/(dri|nvidia)|^(anon_inode:|\/)\[?(drm|dma_?buf|i915)/.test(p),
  "driver's code": (p) => DRIVER.test(p),
  "frames": (p) => /^\/(memfd:|dev\/shm\/|SYSV)/.test(p),
  "other files": (p) => p !== "" && !p.startsWith("["),
};
// Anonymous memory: the C library's heap is [heap] and, for each thread, a block at a multiple of 64 MiB.
const kindOf = (path, start) => Object.keys(KINDS).find((k) => KINDS[k](path))
  ?? (path === "[heap]" || start % (64n << 20n) === 0n ? "C library's heap" : "V8 and the rest");
const COLUMNS = [...Object.keys(KINDS), "C library's heap", "V8 and the rest"];

function memory(smaps) {
  const m = { shared: 0, own: 0, resident: 0, swapped: 0, kinds: Object.fromEntries(COLUMNS.map((k) => [k, 0])) };
  let kind;
  for (const line of smaps.split("\n")) {
    const head = /^([0-9a-f]+)-[0-9a-f]+ \S+ \S+ \S+ \d+\s*(.*)$/.exec(line);
    if (head) { kind = kindOf(head[2], BigInt(`0x${head[1]}`)); continue; }
    const [, name, kb] = /^(\w+):\s+(\d+) kB$/.exec(line) ?? [];
    if (name === "Pss") { m.shared += +kb; m.kinds[kind] += +kb; }
    else if (name === "Private_Dirty") m.own += +kb;
    else if (name === "Rss") m.resident += +kb;
    else if (name === "SwapPss") m.swapped += +kb;
  }
  return m;
}

/** A program's name: its bundle's, or its app folder's where the bundle is only `app`; else the process's. */
function nameOf(args, status) {
  const after = (flag) => { const i = args.indexOf(flag); return i < 0 ? "" : args[i + 1].replace(/\/$/, "").split("/").pop(); };
  const bundle = after("--bundle").replace(/\.mjs$/, "");
  return (bundle && bundle !== "app" ? bundle : after("--app")) || /^Name:\s+(.*)$/m.exec(status)?.[1] || "?";
}

function reading(dir) {
  const card = Object.fromEntries(read(`${dir}/card`).split("\n").filter((l) => /^\s*\d/.test(l)).map((l) => l.trim().split(/\s+/)).map((c) => [c[1], Number(c[3])]));
  const all = fs.readdirSync(dir).filter((f) => f.endsWith(".stat")).map((f) => {
    const pid = f.slice(0, -5), status = read(`${dir}/${pid}.status`), stat = read(`${dir}/${pid}.stat`);
    const args = read(`${dir}/${pid}.cmdline`).split("\0"), smaps = read(`${dir}/${pid}.smaps`);
    const [state, parent, ...more] = stat.slice(stat.lastIndexOf(")") + 2).split(" ");
    return { pid, state, parent, name: nameOf(args, status), isApp: args.includes("--app"), threads: Number(/^Threads:\s+(\d+)/m.exec(status)?.[1] ?? 0),
      start: Number(more[17]), isRead: smaps !== "", card: Number.isFinite(card[pid]) ? card[pid] : undefined, ...memory(smaps) };
  }).filter((p) => p.threads > 0 && p.state !== "Z"); // Z: it has ended, and holds no memory
  const byPid = new Map(all.map((p) => [p.pid, p]));
  const isDesktop = (p) => { for (let q = p; q; q = byPid.get(q.parent)) if (q.pid === compositor) return true; return false; };
  const desktop = all.filter(isDesktop), apps = all.filter((p) => p.isApp && !desktop.includes(p));
  return { desktop, apps, rest: all.filter((p) => !desktop.includes(p) && !apps.includes(p)) };
}

const sum = (list, key) => list.reduce((n, p) => n + (p[key] ?? 0), 0);
const readings = fs.readdirSync(folder).filter((d) => /^\d+$/.test(d)).map((d) => reading(`${folder}/${d}`));
const totals = readings.map((r) => sum(r.desktop, "shared"));
const middle = readings[totals.indexOf([...totals].sort((a, b) => a - b)[totals.length >> 1])];
const started = middle.desktop.find((p) => p.pid === compositor).start / 100;
const { desktop, apps, rest } = middle;
desktop.sort((a, b) => (b.pid === compositor) - (a.pid === compositor) || b.shared - a.shared);
apps.sort((a, b) => b.shared - a.shared);

const machine = {
  arch: process.arch, processors: (read("/proc/cpuinfo").match(/^processor\s*:/gm) ?? []).length,
  hasGraphicsCard: fs.existsSync("/dev/dri") || fs.existsSync("/dev/nvidiactl"),
  desktopSeconds: Math.round(Number(read(`${folder}/uptime`).split(" ")[0]) - started),
};
const short = ({ state, parent, start, isApp, ...p }) => p;
fs.writeFileSync(`${out}.json`, JSON.stringify({ label, machine, unit: "kB, and MB for card", desktopTotals: totals, desktop: desktop.map(short), apps: apps.map(short),
  rest: { processes: rest.length, unread: rest.filter((p) => !p.isRead).length, shared: sum(rest, "shared"), own: sum(rest, "own"), swapped: sum(rest, "swapped") } }, null, 1) + "\n");

const mb = (kb) => (kb / 1024).toFixed(kb && kb < 10240 ? 1 : 0);
const row = (cells) => cells.map((c, i) => (i ? String(c).padStart(12) : String(c).padEnd(24))).join("").trimEnd();
const line = (name, list) => row([name, ...["shared", "own", "resident", "swapped"].map((k) => mb(sum(list, k))), sum(list, "threads"), list.some((p) => p.card !== undefined) ? sum(list, "card") : "-"]);
const text = [
  `The desktop's memory: ${label}`,
  `${machine.arch}, ${machine.processors} processors, ${machine.hasGraphicsCard ? "with a graphics card" : "no graphics card: the processor draws"}; the compositor has run for ${machine.desktopSeconds} s.`,
  `MB; the reading in the middle of ${readings.length} (the desktop's sum in each: ${totals.map(mb).join(", ")}).`, "",
  row(["", "shared out", "its own", "resident", "swapped", "threads", "card"]),
  ...desktop.map((p) => line(p.isRead ? p.name : `${p.name} (NOT READ)`, [p])),
  line("the desktop", desktop), "",
  ...(apps.length ? [...apps.map((p) => line(p.isRead ? p.name : `${p.name} (NOT READ)`, [p])), line("our apps that run", apps), ""] : []),
  line(`the rest, ${rest.length} processes`, rest),
  ...(rest.some((p) => !p.isRead) ? [`  ${rest.filter((p) => !p.isRead).length} of them could not be read: run it as root to have them`] : []), "",
  "Where it is, shared out:",
  row(["", ...COLUMNS.map((k) => k.replace("C library's heap", "C heap").replace("V8 and the rest", "V8, rest").replace("driver's", "drv"))]),
  ...[...desktop, ...apps].filter((p) => p.isRead).map((p) => row([p.name, ...COLUMNS.map((k) => mb(p.kinds[k]))])),
  "",
].join("\n");
fs.writeFileSync(`${out}.txt`, text);
process.stdout.write(text);

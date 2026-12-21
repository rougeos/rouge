#!/usr/bin/env node
// Where the memory of the session's processes goes (T323), read from /proc only.
//
//   node shell_memory_report.mjs                 every process of this user: Rss, Pss, unique set
//                                                size; then, for the desktop's processes (node and
//                                                the compositor), Pss and the rest by kind of mapping
//   node shell_memory_report.mjs --pids 12,34    those processes only
//   node shell_memory_report.mjs --json          the same as JSON (one object), for a harness
//   node shell_memory_report.mjs --match REGEX   which processes get the breakdown (default:
//                                                node|kit|rouge-compositor|painter)
//   node shell_memory_report.mjs --uid 1000      that user's processes (as root); default: this
//                                                user's
//   node shell_memory_report.mjs --children-of P the descendants of process P, and P
//   node shell_memory_report.mjs --pids-only     only the chosen processes' numbers, one line
//
// Read-only and self-contained: it starts nothing, writes nothing, needs no root (it reads the
// /proc files of processes of the user it runs as, and the session's cgroup files when they are
// readable), and uses no network and no package. Needs Node (any version of the last few years).
//
// Kinds are told by the mapping's path, and for anonymous memory by its shape:
//   node binary        the `node` program's own pages (its code, and V8's built-in snapshot,
//                      with ICU's data when ICU is built in, as on nodejs.org's builds)
//   ICU                libicudata, libicuuc, libicui18n (a Node linked against the system's ICU)
//   kit native module  *.node files (our module, kit_node_host.node)
//   GPU user drivers   Mesa, Vulkan loaders and drivers, NVIDIA's libraries, LLVM, libdrm, GBM, EGL
//   GPU device memory  mappings of /dev/dri/*, /dev/nvidia*, dma-bufs and DRM's anonymous files:
//                      buffers the driver maps into the process (counted in Rss when resident)
//   shared buffers     memfd and /dev/shm: wl_shm buffers handed to the compositor, and the like
//   fonts              font files and fontconfig's caches
//   other libraries    every other *.so
//   other files        every other file
//   malloc main heap   [heap] (the C library's main arena)
//   malloc arenas      anonymous 64 MiB-aligned heaps (the C library's per-thread arenas)
//   thread stacks      anonymous mappings right above a guard page of at most 64 KiB
//   other anonymous    the rest: V8's heap and code, large malloc blocks, the renderer's and the
//                      driver's CPU-side buffers
//
// GPU memory the driver keeps on the card is not in any of these: the `drm-*` lines of each DRM
// file's fdinfo say what the kernel driver accounts to the process, where it says it.
import fs from "node:fs";

const args = process.argv.slice(2);
const flag = (n) => args.includes(n);
const opt = (n) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : undefined; };
const JSON_OUT = flag("--json");
const MATCH = new RegExp(opt("--match") || "node|kit|rouge-compositor|painter|MainThread", "i");
const read = (p) => { try { return fs.readFileSync(p, "utf8"); } catch { return null; } };
// --uid N: another user's processes (run as root to read them); default: this user's.
const uid = opt("--uid") !== undefined ? Number(opt("--uid")) : process.getuid();

const KINDS = [
  "node binary", "ICU", "kit native module", "GPU user drivers", "GPU device memory", "shared buffers",
  "fonts", "other libraries", "other files", "malloc main heap", "malloc arenas", "thread stacks", "other anonymous",
];
const FIELDS = ["Rss", "Pss", "Private_Clean", "Private_Dirty", "Shared_Clean", "Shared_Dirty", "Anonymous", "Swap", "SwapPss"];

function kindOfPath(path) {
  const base = path.split("/").pop();
  if (/^node$/.test(base) || /\/bin\/node[0-9.]*$/.test(path)) return "node binary";
  if (/libicu/.test(base)) return "ICU";
  if (/\.node$/.test(base)) return "kit native module";
  if (/^\/dev\/(dri|nvidia)|^anon_inode:(\[?drm|dmabuf|\[?dma)|^\/dmabuf:|^\/drm |^\/i915|^\/amdgpu/.test(path)) return "GPU device memory";
  if (/^\/memfd:|^\/dev\/shm\/|^\/SYSV/.test(path)) return "shared buffers";
  if (/^lib(GL|EGL|GLX|GLES|OpenGL|gbm|drm|glapi|vdpau|va|LLVM|vulkan|nvidia|nv|cuda|gallium|spirv|sensors|elf)\b|^libLLVM|vulkan|nvidia|gallium|mesa|_dri\.so|lvp|radeon|amdgpu|nouveau|intel_|iris|i965|panfrost|freedreno|asahi/.test(base) || /\/dri\/|\/vulkan\/|\/nvidia\//.test(path)) return "GPU user drivers";
  if (/\.(ttf|otf|ttc|pfb|pfa|woff2?)$/i.test(base) || /fontconfig/.test(path)) return "fonts";
  if (/\.so(\.|$)/.test(base)) return "other libraries";
  return "other files";
}

/** The mappings of a process with their smaps fields, each given a kind. */
function mappings(pid) {
  const text = read(`/proc/${pid}/smaps`);
  if (text === null) return null;
  const out = [];
  let cur = null;
  for (const line of text.split("\n")) {
    const head = /^([0-9a-f]+)-([0-9a-f]+) (\S{4}) \S+ \S+ \d+\s*(.*)$/.exec(line);
    if (head) {
      cur = { start: BigInt("0x" + head[1]), end: BigInt("0x" + head[2]), perms: head[3], path: head[4].trim(), f: {} };
      out.push(cur);
      continue;
    }
    const field = /^(\w+):\s+(\d+) kB$/.exec(line);
    if (field && cur) cur.f[field[1]] = Number(field[2]);
  }
  const MiB64 = 64n << 20n;
  for (let i = 0; i < out.length; i++) {
    const m = out[i];
    const p = m.path;
    if (p === "[heap]") m.kind = "malloc main heap";
    else if (p === "[stack]" || p.startsWith("[stack:")) m.kind = "thread stacks";
    else if (p.startsWith("[") || p === "") {
      // A C library arena: a 64 MiB-aligned anonymous heap (its used part rw, the rest ---).
      const prev = out[i - 1];
      const size = m.end - m.start;
      if (m.start % MiB64 === 0n && size <= MiB64 && m.perms.startsWith("rw")) m.kind = "malloc arenas";
      else if (prev && prev.path === "" && prev.perms === "---p" && prev.end === m.start && prev.end - prev.start <= 65536n && m.perms.startsWith("rw") && size <= 16n << 20n) m.kind = "thread stacks";
      else m.kind = "other anonymous";
    } else m.kind = kindOfPath(p);
  }
  return out;
}

function zero() { return Object.fromEntries(FIELDS.map((f) => [f, 0])); }
function add(a, f) { for (const k of FIELDS) a[k] += f[k] || 0; }

function status(pid) {
  const s = read(`/proc/${pid}/status`);
  if (!s) return null;
  const get = (k) => (new RegExp(`^${k}:\\s+(.*)$`, "m").exec(s) || [])[1];
  return { name: get("Name"), uid: Number((get("Uid") || "").split(/\s+/)[0]), threads: Number(get("Threads")), vmRss: parseInt(get("VmRSS") || "0") };
}

function cmdline(pid) {
  const c = read(`/proc/${pid}/cmdline`);
  return c ? c.split("\0").filter(Boolean).join(" ") : "";
}

/** Thread names, counted: which threads a process runs (V8's, the C library's, the driver's). */
function threadNames(pid) {
  const counts = {};
  let tasks = [];
  try { tasks = fs.readdirSync(`/proc/${pid}/task`); } catch { return counts; }
  for (const t of tasks) {
    const n = (read(`/proc/${pid}/task/${t}/comm`) || "?").trim().replace(/[0-9]+$/, "#");
    counts[n] = (counts[n] || 0) + 1;
  }
  return counts;
}

/** What the kernel's DRM driver accounts to the process, from each DRM file's fdinfo. */
function drmInfo(pid) {
  const seen = new Set(), out = [];
  let fds = [];
  try { fds = fs.readdirSync(`/proc/${pid}/fd`); } catch { return out; }
  for (const fd of fds) {
    let target;
    try { target = fs.readlinkSync(`/proc/${pid}/fd/${fd}`); } catch { continue; }
    if (!/^\/dev\/(dri|nvidia)/.test(target)) continue;
    const info = read(`/proc/${pid}/fdinfo/${fd}`) || "";
    const lines = info.split("\n").filter((l) => l.startsWith("drm-"));
    const client = (lines.find((l) => l.startsWith("drm-client-id")) || "").split(/\s+/)[1];
    const key = `${target}#${client || fd}`;
    if (seen.has(key)) continue;
    seen.add(key);
    out.push({ fd: Number(fd), target, drm: lines.filter((l) => /memory|resident|total|shared|purgeable|active|driver|pdev/.test(l)) });
  }
  return out;
}

function breakdown(pid) {
  const maps = mappings(pid);
  if (!maps) return null;
  const byKind = Object.fromEntries(KINDS.map((k) => [k, zero()]));
  const total = zero();
  const files = {};
  for (const m of maps) {
    add(byKind[m.kind], m.f);
    add(total, m.f);
    if (m.path && !m.path.startsWith("[")) {
      files[m.path] ??= { kind: m.kind, ...zero() };
      add(files[m.path], m.f);
    }
  }
  const topFiles = Object.entries(files).map(([path, v]) => ({ path, ...v })).sort((a, b) => b.Pss - a.Pss).slice(0, 25);
  // The largest anonymous mappings (V8's spaces, arenas, the renderer's buffers): their sizes.
  const topAnon = maps.filter((m) => m.path === "" || m.path.startsWith("[anon")).map((m) => ({
    kind: m.kind, perms: m.perms, sizeKb: Number((m.end - m.start) >> 10n), rss: m.f.Rss || 0, privateDirty: m.f.Private_Dirty || 0,
  })).sort((a, b) => b.rss - a.rss).slice(0, 15);
  return { byKind, total, topFiles, topAnon };
}

function cgroupOf(pid) {
  const c = read(`/proc/${pid}/cgroup`) || "";
  const path = (/^0::(.*)$/m.exec(c) || [])[1];
  if (!path) return null;
  const stat = read(`/sys/fs/cgroup${path}/memory.stat`);
  if (!stat) return { path };
  const want = ["anon", "file", "kernel", "kernel_stack", "pagetables", "shmem", "file_mapped", "file_dirty", "sock", "slab"];
  const v = Object.fromEntries(stat.split("\n").map((l) => l.split(" ")).filter(([k]) => want.includes(k)).map(([k, n]) => [k, Number(n)]));
  return { path, stat: v, current: Number((read(`/sys/fs/cgroup${path}/memory.current`) || "0").trim()) };
}

function descendants(root) {
  const kids = {};
  for (const d of fs.readdirSync("/proc")) {
    if (!/^\d+$/.test(d)) continue;
    const st = read(`/proc/${d}/stat`);
    if (!st) continue;
    const ppid = Number(st.slice(st.lastIndexOf(")") + 2).split(" ")[1]);
    (kids[ppid] ??= []).push(Number(d));
  }
  const out = [root], todo = [root];
  while (todo.length) for (const k of kids[todo.pop()] || []) { out.push(k); todo.push(k); }
  return out;
}

// -- Which processes.
let pids;
if (opt("--pids")) pids = opt("--pids").split(",").map(Number);
else if (opt("--children-of")) pids = descendants(Number(opt("--children-of")));
else pids = fs.readdirSync("/proc").filter((d) => /^\d+$/.test(d)).map(Number).filter((p) => { const s = status(p); return s && s.uid === uid && p !== process.pid; });

const procs = [];
for (const pid of pids) {
  const s = status(pid);
  if (!s) continue;
  const roll = read(`/proc/${pid}/smaps_rollup`);
  if (!roll) continue;
  const f = zero();
  for (const line of roll.split("\n")) {
    const m = /^(\w+):\s+(\d+) kB$/.exec(line);
    if (m && m[1] in f) f[m[1]] = Number(m[2]);
  }
  const cmd = cmdline(pid);
  const p = { pid, name: s.name, cmd: cmd.slice(0, 160), threads: s.threads, rollup: f, uss: f.Private_Clean + f.Private_Dirty };
  if (MATCH.test(s.name) || MATCH.test(cmd)) {
    p.detail = breakdown(pid);
    p.threadNames = threadNames(pid);
    p.drm = drmInfo(pid);
  }
  procs.push(p);
}
procs.sort((a, b) => b.rollup.Pss - a.rollup.Pss);

const meminfo = Object.fromEntries((read("/proc/meminfo") || "").split("\n").filter(Boolean).map((l) => { const [k, v] = l.split(":"); return [k, parseInt(v)]; }));
const detailed = procs.filter((p) => p.detail);
const cgroups = {};
for (const p of detailed) { const c = cgroupOf(p.pid); if (c) cgroups[c.path] = c; }
if (flag("--pids-only")) {
  process.stdout.write(procs.map((p) => p.pid).join(" ") + "\n");
  process.exit(0);
}

const result = {
  when: new Date().toISOString(),
  kernel: (read("/proc/sys/kernel/osrelease") || "").trim(),
  nproc: (read("/proc/cpuinfo") || "").split("\n").filter((l) => /^processor\s*:/.test(l)).length,
  meminfo: { MemTotal: meminfo.MemTotal, MemAvailable: meminfo.MemAvailable, Shmem: meminfo.Shmem, Mapped: meminfo.Mapped },
  procs, cgroups,
};

if (JSON_OUT) {
  process.stdout.write(JSON.stringify(result) + "\n");
  process.exit(0);
}

// -- Tables, in kB.
const pad = (s, n) => String(s).padStart(n);
const lpad = (s, n) => String(s).padEnd(n);
console.log(`# shell memory report ${result.when}  kernel ${result.kernel}  cpus ${result.nproc}  MemTotal ${meminfo.MemTotal} kB  MemAvailable ${meminfo.MemAvailable} kB`);
console.log("\n## every process of this user (kB; USS = private clean + private dirty)");
console.log(`${pad("pid", 7)} ${lpad("name", 16)} ${pad("Rss", 8)} ${pad("Pss", 8)} ${pad("USS", 8)} ${pad("Anon", 8)} ${pad("SwapPss", 8)} ${pad("thr", 4)}  command`);
let sumPss = 0;
for (const p of procs) {
  sumPss += p.rollup.Pss;
  console.log(`${pad(p.pid, 7)} ${lpad(p.name, 16)} ${pad(p.rollup.Rss, 8)} ${pad(p.rollup.Pss, 8)} ${pad(p.uss, 8)} ${pad(p.rollup.Anonymous, 8)} ${pad(p.rollup.SwapPss, 8)} ${pad(p.threads, 4)}  ${p.cmd.slice(0, 90)}`);
}
console.log(`${pad("", 7)} ${lpad("sum", 16)} ${pad("", 8)} ${pad(sumPss, 8)}`);

for (const p of detailed) {
  const d = p.detail;
  console.log(`\n## ${p.pid} ${p.name}: by kind (kB)`);
  console.log(`   ${p.cmd}`);
  console.log(`${lpad("kind", 20)} ${pad("Rss", 8)} ${pad("Pss", 8)} ${pad("Priv_Cl", 8)} ${pad("Priv_Di", 8)} ${pad("Shr_Cl", 8)} ${pad("Shr_Di", 8)} ${pad("Swap", 7)}`);
  for (const k of [...KINDS, "total"]) {
    const v = k === "total" ? d.total : d.byKind[k];
    if (k !== "total" && !v.Rss && !v.Swap) continue;
    console.log(`${lpad(k, 20)} ${pad(v.Rss, 8)} ${pad(v.Pss, 8)} ${pad(v.Private_Clean, 8)} ${pad(v.Private_Dirty, 8)} ${pad(v.Shared_Clean, 8)} ${pad(v.Shared_Dirty, 8)} ${pad(v.Swap, 7)}`);
  }
  console.log(`-- files by Pss (kB): Rss Pss Private Shared  path`);
  for (const f of d.topFiles.slice(0, 18)) {
    console.log(`   ${pad(f.Rss, 7)} ${pad(f.Pss, 7)} ${pad(f.Private_Clean + f.Private_Dirty, 7)} ${pad(f.Shared_Clean + f.Shared_Dirty, 7)}  [${f.kind}] ${f.path}`);
  }
  console.log(`-- largest anonymous mappings (kB): size rss private-dirty kind`);
  for (const a of d.topAnon.slice(0, 10)) console.log(`   ${pad(a.sizeKb, 9)} ${pad(a.rss, 7)} ${pad(a.privateDirty, 7)}  ${a.perms} ${a.kind}`);
  console.log(`-- threads: ${Object.entries(p.threadNames).map(([n, c]) => `${n}×${c}`).join(", ")}`);
  for (const g of p.drm) console.log(`-- drm fd ${g.fd} ${g.target}: ${g.drm.join("; ") || "(no drm-* memory lines)"}`);
}

for (const [path, c] of Object.entries(cgroups)) {
  console.log(`\n## cgroup ${path}: memory.current ${c.current ?? "?"} B; ${c.stat ? Object.entries(c.stat).map(([k, v]) => `${k} ${Math.round(v / 1024)} kB`).join(", ") : "memory.stat not readable"}`);
}

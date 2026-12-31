// Shared pure logic for the web preview host: preview-field validation, task file
// front-matter & thread parsing, local URL checking, and atomic status.json updates.
// Runs under plain Node and Electron main with zero external dependencies.

import {createHash} from "node:crypto";
import {
  accessSync,
  constants,
  mkdirSync,
  readdirSync,
  readFileSync,
  renameSync,
  statSync,
  writeFileSync,
} from "node:fs";
import {dirname, isAbsolute, join, resolve} from "node:path";

const BRANCH_RE = /^[A-Za-z0-9][A-Za-z0-9._/-]*$/;
const ROUTE_RE = /^\/[A-Za-z0-9._~/-]*$/;
const WEB_PREVIEW_RE =
  /^web ([A-Za-z0-9][A-Za-z0-9._/-]*): (\/[A-Za-z0-9._~/-]*)$/;
const TASK_ID_INPUT_RE = /^[Tt]?(\d+)$/;
const TASK_FILE_RE = /^T(\d+)(?:-[A-Za-z0-9][A-Za-z0-9-]*)?\.md$/;
const KEY_RE = /^([a-z][a-z-]*):(?: (.*))?$/;
const STAMP_RE = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2})Z$/;
const THREAD_ENTRY_RE =
  /^- (\S+) (owner|agent)(?:, (state|iteration (\d+)))?: (\S.*)$/;
const THREAD_FURTHER_RE = /^ {2,}- (\S.*)$/;
const HEADING_RE = /^## (.+?)\s*$/;
const FENCE_RE = /^\s*(```|~~~)/;

export function normalizeTaskId(raw) {
  const m = TASK_ID_INPUT_RE.exec(String(raw ?? "").trim());
  if (!m) {
    return undefined;
  }
  const num = Number.parseInt(m[1], 10);
  if (!Number.isFinite(num) || num < 0) {
    return undefined;
  }
  return `T${String(num).padStart(3, "0")}`;
}

export function isValidBranch(branch) {
  if (typeof branch !== "string" || !BRANCH_RE.test(branch)) {
    return false;
  }
  if (branch.includes("..") || branch.includes("//")) {
    return false;
  }
  if (/(\.lock|\/|\.)$/.test(branch)) {
    return false;
  }
  return true;
}

export function isValidRoute(route) {
  if (typeof route !== "string" || !ROUTE_RE.test(route)) {
    return false;
  }
  if (route.includes("..") || route.includes("//")) {
    return false;
  }
  return true;
}

// Use the same private store as tools/task preview. The task can name a page,
// but only the local store can select a project to run. Never accept a command.
export function readPageTarget(tasksDir, taskId) {
  const store =
    process.env.TASK_PREVIEW_STORE ||
    join(dirname(resolve(tasksDir)), "build", "preview", "targets.json");
  let entry;
  try {
    entry = JSON.parse(readFileSync(store, "utf8"))[taskId];
  } catch (error) {
    if (error.code !== "ENOENT") {
      throw new Error("Cannot read the private preview targets file.");
    }
  }

  let target;
  if (entry?.devServer !== undefined) {
    const {cwd, route = "/"} = entry.devServer ?? {};
    if (typeof cwd !== "string" || !isAbsolute(cwd) || !isValidRoute(route)) {
      throw new Error(
        "The page needs an absolute project directory and a local route."
      );
    }
    try {
      const vite = join(cwd, "node_modules", ".bin", "vite");
      if (!statSync(vite).isFile()) {
        throw new Error();
      }
      accessSync(vite, constants.X_OK);
    } catch {
      throw new Error("The page project needs an installed Vite executable.");
    }
    target = {devServer: {cwd, route}};
  } else {
    if (!entry?.url) {
      throw new Error(
        "No local preview target for this page. Set a URL or devServer in build/preview/targets.json."
      );
    }
    try {
      if (
        typeof entry.url !== "string" ||
        !/^https:\/\/[^/]/i.test(entry.url) ||
        /[\s\\]/.test(entry.url)
      ) {
        throw new Error();
      }
      const url = new URL(entry.url);
      if (
        url.protocol !== "https:" ||
        !url.hostname ||
        url.username ||
        url.password
      ) {
        throw new Error();
      }
      target = {url: url.href};
    } catch {
      throw new Error(
        "The page needs an HTTPS address without credentials or spaces."
      );
    }
  }

  // Reuse a window only for the same target. Keep paths and URLs out of status.json.
  const pageKey = createHash("sha256")
    .update(JSON.stringify(target))
    .digest("hex");
  return {...target, pageKey};
}

export function parseWebPreviewValue(value) {
  const m = WEB_PREVIEW_RE.exec(String(value ?? "").trim());
  if (!m) {
    return undefined;
  }
  const branch = m[1];
  const route = m[2];
  if (!isValidBranch(branch) || !isValidRoute(route)) {
    return undefined;
  }
  return {kind: "web", branch, route};
}

export function buildLocalPreviewUrl(port, route) {
  if (!Number.isInteger(port) || port < 1 || port > 65535) {
    throw new Error(`Invalid port: ${port}`);
  }
  if (!isValidRoute(route)) {
    throw new Error(`Invalid route: ${route}`);
  }
  const expectedOrigin = `http://127.0.0.1:${port}`;
  const url = new URL(`${expectedOrigin}${route}`);
  if (url.origin !== expectedOrigin || url.search || url.hash) {
    throw new Error(`Preview URL escaped local origin: ${route}`);
  }
  return url.href;
}

export function splitFrontMatter(text) {
  const lines = text.split(/\r?\n/);
  if (lines.length === 0 || lines[0] !== "---") {
    return {fields: {}, body: text};
  }
  let end = -1;
  for (let i = 1; i < lines.length; i++) {
    if (lines[i] === "---") {
      end = i;
      break;
    }
  }
  if (end < 0) {
    return {fields: {}, body: text};
  }
  const fields = {};
  for (let i = 1; i < end; i++) {
    const m = KEY_RE.exec(lines[i]);
    if (m) {
      fields[m[1]] = (m[2] ?? "").trim();
    }
  }
  return {fields, body: lines.slice(end + 1).join("\n")};
}

export function findTaskFile(tasksDir, taskId) {
  const normalized = normalizeTaskId(taskId);
  if (!normalized) {
    return undefined;
  }
  const want = Number.parseInt(normalized.slice(1), 10);
  let names;
  try {
    names = readdirSync(tasksDir);
  } catch {
    return undefined;
  }
  const hits = [];
  for (const name of names) {
    const m = TASK_FILE_RE.exec(name);
    if (m && Number.parseInt(m[1], 10) === want) {
      hits.push(name);
    }
  }
  hits.sort();
  return hits.length === 1 ? join(tasksDir, hits[0]) : undefined;
}

export function parseTaskWebPreviewFile(filePath) {
  const text = readFileSync(filePath, "utf8");
  const {fields} = splitFrontMatter(text);
  const preview = parseWebPreviewValue(fields.preview);
  if (!preview) {
    throw new Error(
      `Task file does not contain a valid 'preview: web <branch>: <route>' field`
    );
  }
  return {
    id: fields.id || "",
    title: fields.title || "",
    kind: "web",
    branch: preview.branch,
    route: preview.route,
  };
}

export function stampSeconds(raw) {
  const m = STAMP_RE.exec(raw);
  if (!m) {
    return undefined;
  }
  const ms = Date.UTC(
    Number(m[1]),
    Number(m[2]) - 1,
    Number(m[3]),
    Number(m[4]),
    Number(m[5]),
    0
  );
  if (!Number.isFinite(ms)) {
    return undefined;
  }
  return Math.floor(ms / 1000);
}

function readThreadEntries(lines) {
  const out = [];
  for (const line of lines) {
    if (!line.trim()) {
      continue;
    }
    const m = THREAD_ENTRY_RE.exec(line);
    const at = m ? stampSeconds(m[1]) : undefined;
    if (m && at !== undefined) {
      const kind =
        m[3] === undefined
          ? "message"
          : m[3] === "state"
            ? "state"
            : "iteration";
      if (m[2] === "owner" && kind !== "message") {
        return undefined;
      }
      out.push({
        at,
        stamp: m[1],
        who: m[2],
        kind,
        iteration: m[4] !== undefined ? Number(m[4]) : undefined,
        lines: [m[5].trim()],
      });
      continue;
    }
    const f = THREAD_FURTHER_RE.exec(line);
    if (f && out.length > 0) {
      out[out.length - 1].lines.push(f[1].trim());
      continue;
    }
    return undefined;
  }
  return out;
}

export function parseTaskThread(text) {
  const {fields, body} = splitFrontMatter(text);
  const lines = body.split(/\r?\n/);
  let fence = false;
  let start = -1;
  let end = lines.length;
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    if (FENCE_RE.test(line)) {
      fence = !fence;
      continue;
    }
    const m = fence ? null : HEADING_RE.exec(line);
    if (!m) {
      continue;
    }
    if (start >= 0) {
      end = i;
      break;
    }
    if (m[1].toLowerCase() === "thread") {
      start = i;
    }
  }
  if (start < 0) {
    return {title: fields.title || "", entries: []};
  }
  const entries = readThreadEntries(lines.slice(start + 1, end));
  return {
    title: fields.title || "",
    entries: entries ?? [],
    malformed: entries === undefined,
  };
}

export function writeStatusAtomic(statusPath, record) {
  const dir = dirname(statusPath);
  mkdirSync(dir, {recursive: true});
  const tmp = `${statusPath}.${process.pid}.${Date.now()}.tmp`;
  writeFileSync(tmp, `${JSON.stringify(record)}\n`, "utf8");
  renameSync(tmp, statusPath);
}

export function readStatus(statusPath) {
  try {
    const parsed = JSON.parse(readFileSync(statusPath, "utf8"));
    return parsed && typeof parsed === "object" ? parsed : undefined;
  } catch {
    return undefined;
  }
}

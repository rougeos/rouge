// What a task's preview button opens (specs/14-task-board.md, "Previews and the thread"), in one
// place: the kinds of target a task file may name, and the one fixed action of each. A task file
// is public and any agent can write it, so the button never runs a string the file holds: the
// file names a target of a known kind, and each kind maps to one program with checked arguments,
// run without a shell. A new kind (a video, a file under build/) is a case here and its words in
// previewButton.tsx. No JSX: runs under plain Node for the unit tests.
import { execFile, execFileSync, spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { t } from "@rouge-kit/intl";

export type PreviewTarget =
  /** The focused canvas: these entries, run from the branch's worktree on this machine. */
  | { readonly kind: "canvas"; readonly branch: string; readonly entries: readonly string[] }
  /** The website at this route, run from the branch's worktree on this machine. */
  | { readonly kind: "web"; readonly branch: string; readonly route: string }
  /** A web page, opened in the preview window as a website is, or in the default browser
   *  (opensInBrowser); its address, or the project on this machine that serves it, is kept off
   *  the task file. */
  | { readonly kind: "page"; readonly name: string };

/** What a preview is doing on this machine: closed, being built (with the time it started and
 *  how long it should take), starting, open, or failed and why. A closed page is `ready`, with
 *  its host (none when a project on this machine serves it), and one with no target here is
 *  `missing`. */
export type PreviewStatus =
  | { readonly state: "closed" }
  | { readonly state: "building"; readonly since: number; readonly estimate: number }
  | { readonly state: "starting"; readonly since: number }
  | { readonly state: "open" }
  | { readonly state: "failed"; readonly reason: string }
  | { readonly state: "ready"; readonly host: string | undefined }
  | { readonly state: "missing" };

/** What the app's root gives the preview's controller: the status of a task's preview, and the
 *  action that opens it. The canvas gives none: its button is disabled. */
export interface Previewer {
  readonly status: (tid: string, target: PreviewTarget) => PreviewStatus;
  readonly open: (tid: string, target: PreviewTarget) => Promise<void>;
}

const CANVAS = /^canvas ([A-Za-z0-9][A-Za-z0-9._/-]*): (\S.*)$/;
const WEB = /^web ([A-Za-z0-9][A-Za-z0-9._/-]*): (\/[A-Za-z0-9._~/-]*)$/;
const PAGE = /^page (\S.*)$/;

const isBranchName = (branch: string): boolean => !(branch.includes("..") || branch.includes("//") || /(\.lock|\/|\.)$/.test(branch));

/** The task's `preview` field as a target, by tools/task's rules; none when it is absent or does
 *  not follow them (validate reports it). */
export function parsePreview(value: string | null | undefined): PreviewTarget | undefined {
  const c = CANVAS.exec(value ?? "");
  if (c) {
    const branch = c[1]!;
    const entries = c[2]!.split(";").map((e) => e.trim());
    if (!isBranchName(branch) || entries.some((e) => !e)) {
      return undefined;
    }
    return { kind: "canvas", branch, entries };
  }
  const w = WEB.exec(value ?? "");
  if (w) {
    const branch = w[1]!;
    const route = w[2]!;
    return isBranchName(branch) && !route.includes("..") && !route.includes("//") ? { kind: "web", branch, route } : undefined;
  }
  const p = PAGE.exec(value ?? "");
  return p ? { kind: "page", name: p[1]!.trim() } : undefined;
}

/** A page's address as tools/task keeps it: https only, with a host, no user name. */
export function checkedPage(url: unknown): URL | undefined {
  if (typeof url !== "string" || /\s/.test(url)) {
    return undefined;
  }
  try {
    const u = new URL(url);
    return u.protocol === "https:" && u.hostname && !u.username && !u.password ? u : undefined;
  } catch {
    return undefined;
  }
}

/** A private page on claude.ai opens only for who is signed in there, which the default browser
 *  is and the preview window, with a profile of its own for each task, is not. */
const opensInBrowser = (url: URL): boolean => url.hostname === "claude.ai";

function readJson(path: string): Record<string, unknown> | undefined {
  try {
    const v = JSON.parse(readFileSync(path, "utf8"));
    return v && typeof v === "object" ? v : undefined;
  } catch {
    return undefined;
  }
}

/** When the process started, in seconds since 1970; none when there is no such process. */
function startOf(pid: number): number | undefined {
  try {
    const at = execFileSync("ps", ["-o", "lstart=", "-p", String(pid)], { env: { ...process.env, LC_ALL: "C", TZ: "UTC0" }, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] });
    return Date.parse(`${at.trim()} UTC`) / 1000;
  } catch {
    return undefined;
  }
}

/** The process that a record names runs. A number is given again once its process has ended: the
 *  record's own had started when the record was written, so one that started later is another, by
 *  dev/preview-record's rule. Asked of the system once in 10 s for each record, not at each look. */
const known = new Map<string, { readonly isSame: boolean; readonly at: number }>();
function isRunning(pid: unknown, since: unknown): boolean {
  if (typeof pid !== "number" || !Number.isInteger(pid) || pid <= 1 || typeof since !== "number") {
    return false;
  }
  try {
    process.kill(pid, 0);
  } catch (e) {
    if ((e as NodeJS.ErrnoException).code !== "EPERM") {
      return false;
    }
  }
  const key = `${pid} ${since}`;
  const now = performance.now();
  let last = known.get(key);
  if (!last || now - last.at > 10_000) {
    const start = startOf(pid);
    last = { isSame: start !== undefined && start <= since + 2, at: now };
    known.set(key, last);
  }
  return last.isSame;
}

/** The previews of the checkout at `root` (the main checkout: the folder that holds tasks/ and
 *  build/). A canvas preview is kit/apps/canvas/dev/preview-mac --task ID, a web one and a page
 *  web/dev/preview-mac --task ID; each writes its state to build/preview/<ID>/status.json. A
 *  page's target is its entry in build/preview/targets.json: a `devServer` (a project on this
 *  machine, which the script runs) or else a `url`. */
export function previewerFor(root: string): Previewer {
  // None when this machine has nothing to open for the page. What a `devServer` holds is the
  // script's to check: it says what is wrong with it as the preview's failure.
  const pageTarget = (tid: string): { readonly host: string | undefined; readonly browserUrl: string | undefined } | undefined => {
    const all = readJson(join(root, "build", "preview", "targets.json"));
    const entry = all?.[tid];
    if (!entry || typeof entry !== "object") {
      return undefined;
    }
    const { url, devServer } = entry as Record<string, unknown>;
    if (devServer !== undefined) {
      return { host: undefined, browserUrl: undefined };
    }
    const checked = checkedPage(url);
    return checked && { host: checked.hostname, browserUrl: opensInBrowser(checked) ? checked.href : undefined };
  };
  // The state the script wrote for this branch ("@page" for a page); closed when it wrote none,
  // or when the process it names is gone.
  const statusOf = (tid: string, branch: string): PreviewStatus => {
    const s = readJson(join(root, "build", "preview", tid, "status.json"));
    if (!s || s.branch !== branch) {
      return { state: "closed" };
    }
    const since = typeof s.since === "number" ? s.since : 0;
    switch (s.state) {
      case "failed":
        return { state: "failed", reason: typeof s.reason === "string" ? s.reason : "" };
      case "building":
        return isRunning(s.pid, s.since) ? { state: "building", since, estimate: typeof s.estimate === "number" ? s.estimate : 0 } : { state: "closed" };
      case "starting":
        return isRunning(s.pid, s.since) ? { state: "starting", since } : { state: "closed" };
      case "open":
        return isRunning(s.pid, s.since) ? { state: "open" } : { state: "closed" };
      default:
        return { state: "closed" };
    }
  };
  return {
    status: (tid, target) => {
      if (target.kind !== "page") {
        return statusOf(tid, target.branch);
      }
      const page = pageTarget(tid);
      if (!page) {
        return { state: "missing" };
      }
      // The browser's page has no window of ours, so no state.
      const status: PreviewStatus = page.browserUrl === undefined ? statusOf(tid, "@page") : { state: "closed" };
      return status.state === "closed" ? { state: "ready", host: page.host } : status;
    },
    open: (tid, target) => new Promise((done, fail) => {
      if (!/^T\d+$/.test(tid)) {
        return fail(new Error(t.string`not a task id: ${tid}`));
      }
      if (target.kind === "page") {
        const page = pageTarget(tid);
        if (!page) {
          return fail(new Error(t.string`the page's address is not on this machine`));
        }
        if (page.browserUrl !== undefined) {
          execFile("open", [page.browserUrl], { timeout: 20_000 }, (err) => (err ? fail(new Error(err.message)) : done()));
          return;
        }
      }
      // The script runs on its own: it builds what the preview needs, opens the window or brings
      // it forward, and writes its state where `status` reads it. The window outlives a press.
      const program = target.kind === "canvas" ? join(root, "kit", "apps", "canvas", "dev", "preview-mac") : join(root, "web", "dev", "preview-mac");
      const child = spawn(program, ["--task", tid],
        // The person pressed: the window may open (kit/packages/cli/node/window-guard.mjs).
        { cwd: root, detached: true, stdio: "ignore", env: { ...process.env, KIT_WINDOW_FOR_OWNER: "1" } });
      child.once("error", (e) => fail(e));
      child.once("spawn", () => {
        child.unref();
        done();
      });
    }),
  };
}

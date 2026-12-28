// A design round in a task (src/thread.ts, src/preview.ts, the parser's `look`): the same rules
// as tools/task, which writes the thread and the preview field (specs/14-task-board.md, "Previews
// and the thread").
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, mkdtempSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { latestIteration, latestState, splitThread, threadMoment } from "../src/thread.ts";
import { checkedPage, parsePreview, previewerFor } from "../src/preview.ts";
import { parseTask } from "../src/parse.ts";
import { replyWith } from "../src/folder.ts";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

// This checkout's tools/task (the main checkout's may be older than the branch under test).
const TOOL = fileURLToPath(new URL("../../../../tools/task", import.meta.url));

const at = (iso) => Date.parse(iso) / 1000;

const THREAD = "## Thread\n\n- 2026-12-21T05:10Z agent, iteration 1: the gold is warmer\n  - look at the top edge\n  - waiting for: your eyes\n"
  + "- 2026-12-21T05:12Z owner: a bit less saturated\n- 2026-12-21T05:12Z agent, state: seen\n";

test("the thread comes out of the body, in order, with its further lines; the rest stays", () => {
  const body = `\n## Goal\n\nWarmer gold.\n\n${THREAD}\n## Log\n\n- 2026-12-21T05:00Z started\n`;
  const { body: rest, thread } = splitThread(body);
  assert.equal(rest, "\n## Goal\n\nWarmer gold.\n\n## Log\n\n- 2026-12-21T05:00Z started\n");
  assert.deepEqual(thread, [
    { at: at("2026-12-21T05:10:00Z"), who: "agent", kind: "iteration", iteration: 1, lines: ["the gold is warmer", "look at the top edge", "waiting for: your eyes"] },
    { at: at("2026-12-21T05:12:00Z"), who: "owner", kind: "message", iteration: undefined, lines: ["a bit less saturated"] },
    { at: at("2026-12-21T05:12:00Z"), who: "agent", kind: "state", iteration: undefined, lines: ["seen"] },
  ]);
  assert.equal(latestIteration(thread), 1);
  assert.equal(threadMoment(thread), "working");
  assert.equal(latestState(thread)?.lines[0], "seen");
});

test("a thread that breaks the rules stays in the body, drawn as Markdown", () => {
  for (const bad of [
    "## Thread\n\n- 2026-12-21T05:10Z coordinator: hello\n",
    "## Thread\n\n- 2026-12-21T05:10Z owner, iteration 1: the owner posts no iteration\n",
    "## Thread\n\n- yesterday owner: x\n",
    "## Thread\n\n  - a further line with no entry\n",
  ]) {
    const { body, thread } = splitThread(bad);
    assert.equal(thread, undefined, bad);
    assert.equal(body, bad);
  }
  assert.deepEqual(splitThread("## Goal\n\ng\n"), { body: "## Goal\n\ng\n", thread: undefined });
});

test("where a round stands: an iteration to look at, the agent at work, the agent's answer", () => {
  const e = (who, kind, iteration) => ({ at: 0, who, kind, iteration, lines: ["x"] });
  assert.equal(threadMoment([]), "empty");
  assert.equal(threadMoment([e("agent", "iteration", 1)]), "look");
  assert.equal(threadMoment([e("agent", "iteration", 1), e("agent", "state")]), "look");
  assert.equal(threadMoment([e("agent", "iteration", 1), e("owner", "message")]), "working");
  assert.equal(threadMoment([e("owner", "message"), e("agent", "message")]), "answered");
  assert.equal(latestIteration([e("agent", "iteration", 1), e("agent", "iteration", 2), e("owner", "message")]), 2);
});

test("the list knows an iteration waits for the owner's eyes, and since when", () => {
  const head = "---\nid: T017\ntitle: t\nstatus: in-progress\nowner: an agent\narea: kit\ncreated: 2026-12-21\nupdated: 2026-12-21T06:00Z\nwaiting: the owner\n"
    + "preview: canvas kit/t232-scene: Lock screen; Liquid pill\n---\n\n## Goal\n\ng\n\n";
  const log = "\n## Log\n\n- 2026-12-21T04:00Z asked: which?\n- 2026-12-21T05:00Z agent, iteration 9: a log line that only looks like one\n";
  let p = parseTask("T017-t.md", head + THREAD.replace(/- \S+ owner.*\n- \S+ agent, state: seen\n/, "") + log);
  assert.ok(p.ok);
  assert.equal(p.task.preview, "canvas kit/t232-scene: Lock screen; Liquid pill");
  assert.equal(p.task.look, 1);
  // the later of the last question and the last iteration in the thread (not a log line)
  assert.equal(p.task.askedAt, at("2026-12-21T05:10:00Z"));
  p = parseTask("T017-t.md", head + THREAD + log);
  assert.equal(p.task.look, null);
  p = parseTask("T017-t.md", head + log);
  assert.equal(p.task.look, null);
  assert.equal(p.task.askedAt, at("2026-12-21T04:00:00Z"));
});

test("a preview is a target of a known kind, never a command", () => {
  assert.deepEqual(parsePreview("canvas kit/t232-scene: Lock screen; Patterns/Liquid pill"),
    { kind: "canvas", branch: "kit/t232-scene", entries: ["Lock screen", "Patterns/Liquid pill"] });
  assert.deepEqual(parsePreview("page App icons: the first set"), { kind: "page", name: "App icons: the first set" });
  for (const bad of [null, undefined, "", "run rm -rf /", "canvas kit/../x: A", "canvas -x: A", "canvas kit/x: A; ", "canvas kit/x", "page "]) {
    assert.equal(parsePreview(bad), undefined, String(bad));
  }
  assert.equal(checkedPage("https://claude.ai/public/artifacts/abc")?.hostname, "claude.ai");
  for (const bad of ["http://claude.ai/x", "file:///etc/passwd", "https://u:p@claude.ai/x", "https://claude.ai/a b", "javascript:alert(1)", 3, undefined]) {
    assert.equal(checkedPage(bad), undefined, String(bad));
  }
});

test("the previewer reads a canvas preview's state and a page's address under build/preview/", () => {
  const root = mkdtempSync(join(tmpdir(), "preview-test-"));
  try {
    const p = previewerFor(root);
    const now = Math.floor(Date.now() / 1000);
    const canvas = parsePreview("canvas kit/a: X");
    const page = parsePreview("page P");
    assert.deepEqual(p.status("T017", canvas), { state: "closed" });
    assert.deepEqual(p.status("T017", page), { state: "missing" });
    mkdirSync(join(root, "build", "preview", "T017"), { recursive: true });
    writeFileSync(join(root, "build", "preview", "targets.json"), JSON.stringify({ T017: { url: "https://claude.ai/x" }, T018: { url: "http://example.com" } }));
    assert.deepEqual(p.status("T017", page), { state: "ready", host: "claude.ai" });
    assert.deepEqual(p.status("T018", page), { state: "missing" });
    const status = (s) => writeFileSync(join(root, "build", "preview", "T017", "status.json"), JSON.stringify(s));
    status({ state: "building", branch: "kit/a", pid: process.pid, since: now, estimate: 120 });
    assert.deepEqual(p.status("T017", canvas), { state: "building", since: now, estimate: 120 });
    // another branch's window, or a process that is gone: closed
    assert.deepEqual(p.status("T017", parsePreview("canvas kit/b: X")), { state: "closed" });
    status({ state: "open", branch: "kit/a", pid: 999999, since: now });
    assert.deepEqual(p.status("T017", canvas), { state: "closed" });
    status({ state: "open", branch: "kit/a", pid: process.pid, since: now });
    assert.deepEqual(p.status("T017", canvas), { state: "open" });
    // the window's number, given since to a program that started after the record was written
    status({ state: "open", branch: "kit/a", pid: process.pid, since: now - 3600 });
    assert.deepEqual(p.status("T017", canvas), { state: "closed" });
    status({ state: "closed", branch: "kit/a", since: now });
    assert.deepEqual(p.status("T017", canvas), { state: "closed" });
    status({ state: "failed", branch: "kit/a", reason: "no worktree has kit/a checked out" });
    assert.deepEqual(p.status("T017", canvas), { state: "failed", reason: "no worktree has kit/a checked out" });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("the owner's message is written by tools/task thread owner, a leading dash and all", async () => {
  const root = mkdtempSync(join(tmpdir(), "reply-test-"));
  const dir = join(root, "tasks");
  try {
    execFileSync("python3", [TOOL, "--dir", dir, "new", "A round", "--owner", "an agent", "--area", "kit", "--goal", "g"]);
    execFileSync("python3", [TOOL, "--dir", dir, "thread", "iteration", "T001", "first look"]);
    const reply = replyWith(dir, TOOL);
    await reply("T001", "- less gold\nand a calmer clock");
    const text = readFileSync(join(dir, "T001-a-round.md"), "utf8");
    assert.match(text, /\n- \S+Z owner: - less gold\n  - and a calmer clock\n/);
    // out of the inbox once the owner has written
    assert.doesNotMatch(text, /^waiting:/m);
    await assert.rejects(reply("T009", "x"), /no task T009/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a web preview is a branch and a route that is a path and nothing else", () => {
  assert.deepEqual(parsePreview("web branding/t1645-home: /"), { kind: "web", branch: "branding/t1645-home", route: "/" });
  assert.deepEqual(parsePreview("web kit/a: /a/b_c~d.e-f"), { kind: "web", branch: "kit/a", route: "/a/b_c~d.e-f" });
  for (const bad of ["web kit/a: a", "web kit/a: //a", "web kit/a: /a//b", "web kit/a: /a/..", "web kit/a: /a b", "web kit/a: /a;b",
    "web kit/a: /a?q=1", "web kit/a: /a#f", "web kit/a: /a\n", "web kit/a: /$(x)", "web kit/../a: /", "web kit//a: /", "web kit/a.lock: /", "web -a: /"]) {
    assert.equal(parsePreview(bad), undefined, bad);
  }
});

test("a web preview starts web/dev/preview-mac with the task's id, and reads the canvas preview's status file", async () => {
  const root = mkdtempSync(join(tmpdir(), "web-preview-test-"));
  try {
    const p = previewerFor(root);
    const web = parsePreview("web kit/a: /");
    // the program not there: the press fails, and says why
    await assert.rejects(p.open("T017", web), /ENOENT/);
    mkdirSync(join(root, "web", "dev"), { recursive: true });
    writeFileSync(join(root, "web", "dev", "preview-mac"), "#!/bin/sh\necho \"$@\" > args.tmp && mv args.tmp args\n", { mode: 0o755 });
    await p.open("T017", web);
    for (let i = 0; i < 500 && !existsSync(join(root, "args")); i++) {
      await new Promise((r) => setTimeout(r, 10));
    }
    assert.equal(readFileSync(join(root, "args"), "utf8"), "--task T017\n");
    mkdirSync(join(root, "build", "preview", "T017"), { recursive: true });
    const status = (s) => writeFileSync(join(root, "build", "preview", "T017", "status.json"), JSON.stringify(s));
    assert.deepEqual(p.status("T017", web), { state: "closed" });
    status({ state: "failed", branch: "kit/a", reason: "r" });
    assert.deepEqual(p.status("T017", web), { state: "failed", reason: "r" });
    status({ state: "open", branch: "kit/a", pid: process.pid, since: Date.now() / 1000 });
    assert.deepEqual(p.status("T017", web), { state: "open" });
    assert.deepEqual(p.status("T017", parsePreview("web kit/b: /")), { state: "closed" });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

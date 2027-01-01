#!/usr/bin/env node
// A stand-in for rouge-menus, for appMenus.test.mjs. It writes what it is told into FAKE_READER_LOG, gives each
// window it is told of the next binding, but for the same one told again, and says of its menus what their path
// asks for:
//
// - `/menus`: ready, and read whole when it is asked. `/late`: the same, and after it says so, a line of the
//   binding before. `/huge`: ready, and whole it is a line longer than the desktop reads. `/silent`: no answer.
// - `/odd`: ready, after lines that are none of its own. `/ends`: ready, and once it was read whole there is no menu
//   any more, under the next binding. `/two`: asked for the whole twice, it answers both then, the first with "Old".
// - `/busy` and `/stuck`: it takes no line for a second, or for longer than it may.
// - `/slow`: ready, and only after a quarter of a second. `/grows`: a menu that is opened has another item soon after,
//   and the bar another title. A menu that is opened is ready; the one with the number 4 is not there.
// - `/declared`: ready, and whole or opened its row is one of a declared menu, with a shortcut to press.
// - `/dies`: it ends as it is told of it.
// - An item with the number 99 is refused; one with the number 66 ends it.
//
// With FAKE_READER=otherwise it is another program, whose only line comes after its end.
import { spawn } from "node:child_process";
import { appendFileSync } from "node:fs";
import { createInterface } from "node:readline";

const note = (what) => appendFileSync(process.env.FAKE_READER_LOG, `${JSON.stringify(what)}\n`);
const say = (line) => process.stdout.write(`${JSON.stringify(line)}\n`);
const ITEMS = [{ id: 1, title: "File", isMenu: true, items: [{ id: 2, title: "New", shortcut: ["Super", "N"] }] }];
const DECLARED = [{ id: 1, title: "File", isMenu: true, items: [{ id: 2, title: "New", shortcut: ["Control", "N"], isChord: true }] }];
let binding = 0;
let before;
let held;
const rests = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);

note("started");
if (process.env.FAKE_READER === "otherwise") {
  spawn("sh", ["-c", "sleep 0.3; echo another program"], { stdio: ["ignore", "inherit", "ignore"], detached: true }).unref();
  process.exit(0);
}
say({ family: "menus", protocol: 1 });
createInterface({ input: process.stdin }).on("line", (text) => {
  const line = JSON.parse(text);
  note(line);
  if ("front" in line) {
    // (A sandboxed app's window that says of no menus has declared ones.)
    const front = line.front?.client?.sandbox ? { menus: { path: "/declared" }, ...line.front } : line.front;
    const place = JSON.stringify([front?.window, front?.menus]);
    if (place === before) return;
    before = place;
    if (front?.menus === undefined) return;
    if (front.menus.path === "/dies") process.exit(5);
    if (front.menus.path === "/busy") rests(1000);
    if (front.menus.path === "/stuck") rests(20_000);
    if (front.menus.path === "/odd") process.stdout.write('null\n4\n"text"\n[]\nno json\n');
    binding += 1;
    const of = { window: front.window, binding };
    if (front.menus.path === "/slow") rests(250);
    if (front.menus.path !== "/silent") say({ ...of, state: "ready", items: [{ id: 1, title: "File", isMenu: true }] });
    else say({ ...of, state: "silent" });
    if (front.menus.path === "/late") say({ ...of, binding: binding - 1, state: "none" });
  } else if (line.all) {
    say({ window: line.window, binding: line.binding - 1, all: line.all, state: "ready", items: [{ id: 7, title: "Of another binding" }] });
    if (before.includes("/two") && !held) {
      held = line;
      return;
    }
    if (held) say({ ...held, state: "ready", items: [{ ...ITEMS[0], items: [{ id: 2, title: "Old" }] }] });
    held = undefined;
    const isHuge = before.includes("/huge");
    say({ ...line, state: "ready", items: before.includes("/declared") ? DECLARED : isHuge ? [{ ...ITEMS[0], title: "File".repeat(300_000) }] : ITEMS });
    if (before.includes("/ends")) {
      binding += 1;
      say({ window: line.window, binding, state: "none" });
    }
  } else if (line.open) {
    const { window, binding: of, open: menu } = line;
    say({ window, binding: of, menu: 40, state: "ready", items: [{ id: 41, title: "Of another menu" }] });
    if (menu === 4) say({ window, binding: of, menu, state: "none" });
    else say({ window, binding: of, menu, state: "ready", items: ITEMS[0].items });
    if (before.includes("/grows")) {
      say({ window, binding: of, state: "ready", items: [{ id: 1, title: "File", isMenu: true }, { id: 5, title: "Edit", isMenu: true }] });
      say({ window, binding: of, menu, state: "ready", items: [...ITEMS[0].items, { id: 3, title: "Close" }] });
    }
  } else if (line.press === 99) {
    say({ ...line, state: "refused" });
  } else if (line.press === 66) {
    process.exit(5);
  }
}).on("close", () => process.exit(0));

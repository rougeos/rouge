#!/usr/bin/env node
// A stand-in for rouge-menus, for appMenus.test.mjs. It writes what it is told into FAKE_READER_LOG, gives each
// window it is told of the next binding, but for the same one told again, and says of its menus what their path
// asks for:
//
// - `/menus`: ready, and read whole when it is asked. `/late`: the same, and before it says so, a line of the
//   binding before. `/huge`: ready, and whole it is a line longer than the desktop reads. `/silent`: no answer.
// - An item with the number 99 is refused; one with the number 66 ends it.
import { appendFileSync } from "node:fs";
import { createInterface } from "node:readline";

const note = (what) => appendFileSync(process.env.FAKE_READER_LOG, `${JSON.stringify(what)}\n`);
const say = (line) => process.stdout.write(`${JSON.stringify(line)}\n`);
const ITEMS = [{ id: 1, title: "File", isMenu: true, items: [{ id: 2, title: "New", shortcut: ["Super", "N"] }] }];
let binding = 0;
let before;

note("started");
say({ family: "menus", protocol: 1 });
createInterface({ input: process.stdin }).on("line", (text) => {
  const line = JSON.parse(text);
  note(line);
  if ("front" in line) {
    const place = JSON.stringify([line.front?.window, line.front?.menus]);
    if (place === before) return;
    before = place;
    const { front } = line;
    if (front?.menus === undefined) return;
    binding += 1;
    const of = { window: front.window, binding };
    if (front.menus.path === "/late") say({ ...of, binding: binding - 1, state: "none" });
    if (front.menus.path !== "/silent") say({ ...of, state: "ready", items: [{ id: 1, title: "File", isMenu: true }] });
    else say({ ...of, state: "silent" });
  } else if (line.all) {
    say({ window: line.window, binding: line.binding - 1, all: true, state: "ready", items: [{ id: 7, title: "Of another binding" }] });
    const isHuge = before.includes("/huge");
    say({ ...line, state: "ready", items: isHuge ? [{ ...ITEMS[0], title: "File".repeat(300_000) }] : ITEMS });
  } else if (line.press === 99) {
    say({ ...line, state: "refused" });
  } else if (line.press === 66) {
    process.exit(5);
  }
}).on("close", () => process.exit(0));

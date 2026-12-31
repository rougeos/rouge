// No window for an agent on a Mac (node/window-guard.mjs, T2924).
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { AGENT_VARIABLES, WINDOW_MARKS, windowRefusal } from "../node/window-guard.mjs";

const mac = (env, backendArgs = []) => windowRefusal({ platform: "darwin", env, backendArgs });

test("a person's start opens its window; an agent's is refused, in one line", () => {
  assert.equal(mac({ HOME: "/h" }), undefined);
  for (const name of AGENT_VARIABLES) {
    const why = mac({ [name]: "1" });
    assert.match(why, new RegExp(`no window opens for an agent.*${name}.*snapshot-mac`));
    assert.ok(!why.includes("\n"));
  }
});

test("only a Mac is anybody's desk here", () => {
  assert.equal(windowRefusal({ platform: "linux", env: { CLAUDECODE: "1" }, backendArgs: [] }), undefined);
});

test("the person's press and the test machine are let through, by their own mark set to 1", () => {
  for (const name of WINDOW_MARKS) {
    assert.equal(mac({ CLAUDECODE: "1", [name]: "1" }), undefined);
    assert.ok(mac({ CLAUDECODE: "1", [name]: "0" }));
  }
});

test("only the off-screen host is let through: --scale alone opens a window", () => {
  const agent = { CLAUDECODE: "1", KIT_INSPECT: "/s" };
  assert.equal(mac(agent, ["--realtime", "--scale", "2"]), undefined);
  assert.ok(mac(agent, ["--scale", "2"]));
  assert.ok(mac(agent, ["--realtime", "--native"]));
  assert.ok(mac({ CLAUDECODE: "1" }, ["--realtime"]), "without the inspect socket the renderer's host is not the off-screen one");
});

test("a refused start ends with 1, before anything is loaded", { skip: process.platform !== "darwin" && "the guard is for a Mac" }, () => {
  const guard = new URL("../node/window-guard.mjs", import.meta.url).href;
  const ran = (env) => spawnSync(process.execPath, ["--input-type=module", "-e", `(await import(${JSON.stringify(guard)})).refuseAgentWindow([]); console.log(process.env.KIT_WINDOW_FOR_OWNER ?? "gone")`], { env, encoding: "utf8" });
  const refused = ran({ CLAUDECODE: "1" });
  assert.equal(refused.status, 1);
  assert.equal(refused.stdout, "");
  assert.match(refused.stderr, /no window opens for an agent/);
  const pressed = ran({ CLAUDECODE: "1", KIT_WINDOW_FOR_OWNER: "1" });
  assert.equal(pressed.status, 0);
  assert.equal(pressed.stdout, "gone\n");
});

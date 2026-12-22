// The session's files for an app (node/service-files.mjs): what kit-react service-files writes.
import { test } from "node:test";
import assert from "node:assert/strict";
import { serviceFiles, systemdEscape, unitName } from "../node/service-files.mjs";

const keys = (text) => text.split("\n").filter((l) => l.includes("=") && !l.startsWith("#")).map((l) => l.slice(0, l.indexOf("=")));

test("the unit is named as spec 32 names an app's unit, escaped as systemd escapes it", () => {
  assert.equal(unitName("io.rouge.Files"), "app-io.rouge.Files.service");
  assert.equal(unitName("io.rouge.my-app"), "app-io.rouge.my\\x2dapp.service");
  assert.equal(systemdEscape(".x/y z"), "\\x2ex-y\\x20z");
});

test("an app that runs without a window starts with none, with two pools, and comes back after a crash", () => {
  const f = serviceFiles({ id: "io.rouge.Files", name: "Files", runsWithoutWindow: true }, { installed: "/usr/lib/rouge/apps/files" });
  assert.deepEqual(Object.keys(f), ["applications/io.rouge.Files.desktop", "dbus-1/services/io.rouge.Files.service", "systemd/user/app-io.rouge.Files.service"]);
  const unit = f["systemd/user/app-io.rouge.Files.service"];
  assert.match(unit, /^ExecStart=\/usr\/bin\/kit-react start --app \/usr\/lib\/rouge\/apps\/files --bundle \/usr\/lib\/rouge\/apps\/files\/dist\/app\.mjs --windowless$/m);
  assert.match(unit, /^Environment=MALLOC_ARENA_MAX=2$/m);
  assert.match(unit, /^Slice=app\.slice$/m);
  assert.match(unit, /^Type=exec$/m);
  assert.deepEqual(keys(unit), ["Description", "StartLimitBurst", "StartLimitIntervalSec", "Type", "Slice", "ExecStart", "Environment", "Restart", "RestartSec", "TimeoutStopSec"]);
  const bus = f["dbus-1/services/io.rouge.Files.service"];
  assert.deepEqual(keys(bus), ["Name", "Exec", "SystemdService"]);
  assert.match(bus, /^Exec=\/bin\/false$/m);
  assert.match(bus, /^SystemdService=app-io\.rouge\.Files\.service$/m);
  assert.match(f["applications/io.rouge.Files.desktop"], /^DBusActivatable=true$/m);
});

test("an app without the field starts with its window, without the pools, and is not restarted", () => {
  const unit = serviceFiles({ id: "io.rouge.Tasks", name: "Tasks" }, { installed: "/usr/lib/rouge/apps/tasks" })["systemd/user/app-io.rouge.Tasks.service"];
  assert.doesNotMatch(unit, /--windowless|MALLOC_ARENA_MAX|Restart=/);
  assert.deepEqual(keys(unit), ["Description", "Type", "Slice", "ExecStart", "TimeoutStopSec"]);
});

test("refused: no id, no window, a path that is not absolute or holds a blank, a name on two lines", () => {
  assert.throws(() => serviceFiles({ name: "X" }, { installed: "/a" }), /no id/);
  assert.throws(() => serviceFiles({ id: "io.rouge.Dock", hasWindow: false }, { installed: "/a" }), /no window/);
  assert.throws(() => serviceFiles({ id: "io.rouge.X" }, { installed: "apps/x" }), /not an absolute path/);
  assert.throws(() => serviceFiles({ id: "io.rouge.X" }, { installed: "/a b" }), /blank/);
  assert.throws(() => serviceFiles({ id: "io.rouge.X", name: "X\nExec=/bin/sh" }, { installed: "/a" }), /line break/);
});

test("a unit name over systemd's 255 bytes is refused when the files are made", () => {
  const long = `io.rouge.${"a".repeat(240)}`;
  assert.throws(() => serviceFiles({ id: long }, { installed: "/a" }), /255/);
  // Escaping makes it longer: 60 dashes are 240 bytes in the unit's name.
  assert.throws(() => serviceFiles({ id: `io.rouge.a${"-b".repeat(60)}` }, { installed: "/a" }), /255/);
  assert.doesNotThrow(() => serviceFiles({ id: `io.rouge.${"a".repeat(230)}` }, { installed: "/a" }));
});

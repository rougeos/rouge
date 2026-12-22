// The session's files for an app (node/service-files.mjs): what kit-react service-files writes.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { START_LIMIT_BURST, START_LIMIT_INTERVAL_S, serviceFiles, systemdEscape, unitName } from "../node/service-files.mjs";

const keys = (text) => text.split("\n").filter((l) => l.includes("=") && !l.startsWith("#")).map((l) => l.slice(0, l.indexOf("=")));

test("the unit is named as spec 32 names an app's unit, escaped as systemd escapes it", () => {
  assert.equal(unitName("com.rougeos.Files"), "app-com.rougeos.Files.service");
  assert.equal(unitName("com.rougeos.my-app"), "app-com.rougeos.my\\x2dapp.service");
  assert.equal(systemdEscape(".x/y z"), "\\x2ex-y\\x20z");
});

test("an app that runs without a window starts with none, with two pools, and comes back after a crash", () => {
  const f = serviceFiles({ id: "com.rougeos.Files", name: "Files", runsWithoutWindow: true }, { installed: "/usr/lib/rouge/apps/files" });
  assert.deepEqual(Object.keys(f), ["applications/com.rougeos.Files.desktop", "dbus-1/services/com.rougeos.Files.service", "systemd/user/app-com.rougeos.Files.service"]);
  const unit = f["systemd/user/app-com.rougeos.Files.service"];
  assert.match(unit, /^ExecStart=\/usr\/bin\/kit-react start --app \/usr\/lib\/rouge\/apps\/files --bundle \/usr\/lib\/rouge\/apps\/files\/dist\/app\.mjs --windowless --from-bus$/m);
  assert.match(unit, /^Environment=MALLOC_ARENA_MAX=2$/m);
  assert.match(unit, /^Slice=app\.slice$/m);
  // The unit follows the app's name (T579): stopped as the name goes, started once it is owned.
  assert.match(unit, /^Type=dbus$/m);
  assert.match(unit, /^BusName=com\.rougeos\.Files$/m);
  assert.deepEqual(keys(unit), ["Description", "StartLimitBurst", "StartLimitIntervalSec", "Type", "BusName", "Slice", "ExecStart", "Environment", "Restart", "RestartSec", "TimeoutStopSec"]);
  const bus = f["dbus-1/services/com.rougeos.Files.service"];
  assert.deepEqual(keys(bus), ["Name", "Exec", "SystemdService"]);
  assert.match(bus, /^Exec=\/bin\/false$/m);
  assert.match(bus, /^SystemdService=app-com\.rougeos\.Files\.service$/m);
  assert.match(f["applications/com.rougeos.Files.desktop"], /^DBusActivatable=true$/m);
});

test("an app without the field starts with its window, without the pools, and is not restarted", () => {
  const unit = serviceFiles({ id: "com.rougeos.Tasks", name: "Tasks" }, { installed: "/usr/lib/rouge/apps/tasks" })["systemd/user/app-com.rougeos.Tasks.service"];
  assert.doesNotMatch(unit, /--windowless|MALLOC_ARENA_MAX|Restart=/);
  assert.match(unit, /^ExecStart=.* --from-bus$/m);
  assert.deepEqual(keys(unit), ["Description", "Type", "BusName", "Slice", "ExecStart", "TimeoutStopSec"]);
  assert.match(unit, /^Type=dbus$/m);
});

test("refused: no id, no window, a path that is not absolute or holds a blank, a name on two lines", () => {
  assert.throws(() => serviceFiles({ name: "X" }, { installed: "/a" }), /no id/);
  assert.throws(() => serviceFiles({ id: "com.rougeos.Dock", hasWindow: false }, { installed: "/a" }), /no window/);
  assert.throws(() => serviceFiles({ id: "com.rougeos.X" }, { installed: "apps/x" }), /not an absolute path/);
  assert.throws(() => serviceFiles({ id: "com.rougeos.X" }, { installed: "/a b" }), /blank/);
  assert.throws(() => serviceFiles({ id: "com.rougeos.X", name: "X\nExec=/bin/sh" }, { installed: "/a" }), /line break/);
});

test("a unit name over systemd's 255 bytes is refused when the files are made", () => {
  const long = `com.rougeos.${"a".repeat(240)}`;
  assert.throws(() => serviceFiles({ id: long }, { installed: "/a" }), /255/);
  // Escaping makes it longer: 60 dashes are 240 bytes in the unit's name.
  assert.throws(() => serviceFiles({ id: `com.rougeos.a${"-b".repeat(60)}` }, { installed: "/a" }), /255/);
  assert.doesNotThrow(() => serviceFiles({ id: `com.rougeos.${"a".repeat(230)}` }, { installed: "/a" }));
});

test("every unit runs in app.slice, the group the owner check names (kit_core::launch::unit_cgroup)", () => {
  // A second start hands its launch only to a process in exactly
  // /user.slice/user-UID.slice/user@UID.service/app.slice/app-ID.service: without Slice=app.slice
  // the user manager would put the unit elsewhere, and every launch on the image would be refused.
  for (const decl of [{ id: "com.rougeos.Files", runsWithoutWindow: true }, { id: "com.rougeos.Tasks" }]) {
    const unit = serviceFiles(decl, { installed: "/a" })[`systemd/user/app-${decl.id}.service`];
    assert.match(unit, /^Slice=app\.slice$/m);
  }
});

test("the files carry no window flag: the started app reads its size and title bar from its declaration (T561)", () => {
  const f = serviceFiles({ id: "com.rougeos.Files", name: "Files", runsWithoutWindow: true, size: [980, 600], titleBar: "hidden" }, { installed: "/usr/lib/rouge/apps/files" });
  for (const text of Object.values(f)) assert.doesNotMatch(text, /--size|--title-bar|KIT_TITLE_BAR/);
});

test("the kinds the app opens are its desktop entry's MimeType, with %F in its Exec, and an app that opens none has neither (T558)", () => {
  const files = serviceFiles({ id: "com.rougeos.Files", name: "Files", opens: ["inode/directory"] }, { installed: "/usr/lib/rouge/apps/files" });
  assert.match(files["applications/com.rougeos.Files.desktop"], /^MimeType=inode\/directory;$/m);
  assert.match(files["applications/com.rougeos.Files.desktop"], /^Exec=\/usr\/bin\/kit-react start --app \/usr\/lib\/rouge\/apps\/files --bundle \/usr\/lib\/rouge\/apps\/files\/dist\/app\.mjs --files %F$/m);
  // The unit's start is the bus's: its paths come in the call, never on its command line.
  assert.doesNotMatch(files["systemd/user/app-com.rougeos.Files.service"], /--files|%F/);
  const two = serviceFiles({ id: "com.rougeos.View", name: "View", opens: ["image/png", "text/*"] }, { installed: "/usr/lib/rouge/apps/view" });
  assert.match(two["applications/com.rougeos.View.desktop"], /^MimeType=image\/png;text\/\*;$/m);
  const none = serviceFiles({ id: "com.rougeos.Tasks", name: "Tasks" }, { installed: "/usr/lib/rouge/apps/tasks" });
  assert.doesNotMatch(none["applications/com.rougeos.Tasks.desktop"], /MimeType/);
  assert.match(none["applications/com.rougeos.Tasks.desktop"], /^Exec=\/usr\/bin\/kit-react start --app \/usr\/lib\/rouge\/apps\/tasks --bundle \/usr\/lib\/rouge\/apps\/tasks\/dist\/app\.mjs$/m);
});

test("refused calls cannot spend a kept app's start limit (T558)", () => {
  // A start by the bus whose calls are all refused stays QUIET_FOR after the last, no less than the
  // limit's whole interval: it outlives the interval it began in, and while it lives a valid call
  // goes to it, so a valid call's start after it is the only start in its interval, whatever
  // starts of its own the app had before (two, a crash's restart, then the refused one: the
  // reading of T558's second review).
  const bus = readFileSync(new URL("../../../crates/backend-rune/src/bus.rs", import.meta.url), "utf8");
  const quiet = Number(bus.match(/const QUIET_FOR: Duration = Duration::from_secs\((\d+)\);/)?.[1]);
  assert.ok(quiet > 0, "bus.rs states QUIET_FOR in seconds");
  assert.ok(quiet >= START_LIMIT_INTERVAL_S, `QUIET_FOR ${quiet} s >= StartLimitIntervalSec ${START_LIMIT_INTERVAL_S} s`);
  // systemd's default interval for the other units: 10 s.
  assert.ok(quiet >= 10);
  // And the unit says what the test read.
  const unit = serviceFiles({ id: "com.rougeos.Files", name: "Files", runsWithoutWindow: true }, { installed: "/usr/lib/rouge/apps/files" })["systemd/user/app-com.rougeos.Files.service"];
  assert.match(unit, new RegExp(`^StartLimitBurst=${START_LIMIT_BURST}$`, "m"));
  assert.match(unit, new RegExp(`^StartLimitIntervalSec=${START_LIMIT_INTERVAL_S}$`, "m"));
});

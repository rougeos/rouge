// The session's files for an app (node/service-files.mjs): what kit-react service-files writes.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { APPS, KIT } from "../node/create.mjs";
import { opensReadOnly, serviceFiles, systemdEscape, unitName, writeServiceFiles } from "../node/service-files.mjs";
import { endedWell } from "../node/did-not-start.mjs";

const keys = (text) => text.split("\n").filter((l) => l.includes("=") && !l.startsWith("#")).map((l) => l.slice(0, l.indexOf("=")));

test("the unit is named as spec 32 names an app's unit, escaped as systemd escapes it", () => {
  assert.equal(unitName("com.rougeos.Files"), "app-com.rougeos.Files.service");
  assert.equal(unitName("com.rougeos.my-app"), "app-com.rougeos.my\\x2dapp.service");
  assert.equal(systemdEscape(".x/y z"), "\\x2ex-y\\x20z");
});

test("an app that runs without a window starts with none, and comes back after a crash", () => {
  const f = serviceFiles({ id: "com.rougeos.Files", name: "Files", runsWithoutWindow: true }, { installed: "/usr/lib/rouge/apps/files" });
  assert.deepEqual(Object.keys(f), ["applications/com.rougeos.Files.desktop", "dbus-1/services/com.rougeos.Files.service", "systemd/user/app-com.rougeos.Files.service"]);
  const unit = f["systemd/user/app-com.rougeos.Files.service"];
  assert.match(unit, /^ExecStart=\/usr\/bin\/kit-react start --app \/usr\/lib\/rouge\/apps\/files --bundle \/usr\/lib\/rouge\/apps\/files\/dist\/app\.mjs --windowless --from-bus$/m);
  assert.match(unit, /^Slice=app\.slice$/m);
  // The unit follows the app's name (T579): stopped as the name goes, started once it is owned.
  assert.match(unit, /^Type=dbus$/m);
  assert.match(unit, /^BusName=com\.rougeos\.Files$/m);
  assert.deepEqual(keys(unit), ["Description", "StartLimitIntervalSec", "After", "PartOf", "Type", "BusName", "Slice", "ExecStart", "ExecStopPost", "Restart", "RestartSec", "RestartSteps", "RestartMaxDelaySec", "TimeoutStopSec"]);
  const bus = f["dbus-1/services/com.rougeos.Files.service"];
  assert.deepEqual(keys(bus), ["Name", "Exec", "SystemdService"]);
  assert.match(bus, /^Exec=\/bin\/false$/m);
  assert.match(bus, /^SystemdService=app-com\.rougeos\.Files\.service$/m);
  // Standard launchers run the Exec (T1315); ours reads our own line and calls the bus.
  assert.match(f["applications/com.rougeos.Files.desktop"], /^X-Rouge-OnBus=true$/m);
  assert.doesNotMatch(f["applications/com.rougeos.Files.desktop"], /DBusActivatable/);
});

test("an app that opens in one place only is called on the bus by everyone, so its caller hears a refusal (D504)", () => {
  const entry = serviceFiles({ id: "com.rougeos.Files", name: "Files", opens: ["inode/directory"], opensWithin: "home" }, { installed: "/usr/lib/rouge/apps/files" })["applications/com.rougeos.Files.desktop"];
  assert.match(entry, /^DBusActivatable=true$/m);
  assert.match(entry, /^X-Rouge-OnBus=true$/m);
  assert.match(entry, /^Exec=.* --files %F$/m);
});

test("an app without the field starts with its window, and is not restarted", () => {
  const unit = serviceFiles({ id: "com.rougeos.Tasks", name: "Tasks" }, { installed: "/usr/lib/rouge/apps/tasks" })["systemd/user/app-com.rougeos.Tasks.service"];
  assert.doesNotMatch(unit, /--windowless|Restart=/);
  assert.match(unit, /^ExecStart=.* --from-bus$/m);
  assert.deepEqual(keys(unit), ["Description", "StartLimitIntervalSec", "Type", "BusName", "Slice", "ExecStart", "ExecStopPost", "TimeoutStopSec"]);
  assert.match(unit, /^Type=dbus$/m);
});

test("each stop of any app's unit answers for a start that never had its name, whatever becomes of that answer", () => {
  for (const runsWithoutWindow of [true, false]) {
    const unit = serviceFiles({ id: "com.rougeos.my-app", name: "A", runsWithoutWindow }, { installed: "/usr/lib/rouge/apps/a" })["systemd/user/app-com.rougeos.my\\x2dapp.service"];
    assert.match(unit, /^ExecStopPost=-\/usr\/bin\/kit-react did-not-start com\.rougeos\.my-app$/m);
  }
});

test("a unit that ended with status 0 needs no answer; one that was killed or failed may", () => {
  assert.ok(endedWell({ SERVICE_RESULT: "success", EXIT_CODE: "exited", EXIT_STATUS: "0" }));
  assert.ok(!endedWell({ SERVICE_RESULT: "success", EXIT_CODE: "killed", EXIT_STATUS: "TERM" }));
  assert.ok(!endedWell({ SERVICE_RESULT: "exit-code", EXIT_CODE: "exited", EXIT_STATUS: "1" }));
  // Ended by the manager for taking too long to start, its own closing exiting with 0; and one whose
  // program could not begin, with a status left in the manager's own environment.
  assert.ok(!endedWell({ SERVICE_RESULT: "timeout", EXIT_CODE: "exited", EXIT_STATUS: "0" }));
  assert.ok(!endedWell({ SERVICE_RESULT: "resources", EXIT_CODE: "exited", EXIT_STATUS: "0" }));
  assert.ok(!endedWell({}));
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

test("an app that only shows files says so in its desktop entry, and changes nothing else (D239, T920)", () => {
  const made = (extra) => serviceFiles({ id: "com.rougeos.Preview", name: "Preview", opens: ["image/png"], ...extra }, { installed: "/usr/lib/rouge/apps/preview" });
  const [viewer, editor] = [made({ opensReadOnly: true }), made({})];
  const entry = "applications/com.rougeos.Preview.desktop";
  assert.match(viewer[entry], /^MimeType=image\/png;\nX-Rouge-OpensReadOnly=true$/m);
  assert.doesNotMatch(editor[entry], /X-Rouge-OpensReadOnly/);
  assert.deepEqual({ ...viewer, [entry]: viewer[entry].replace("X-Rouge-OpensReadOnly=true\n", "") }, editor);
});

test("the line is the one the base system's check of the image's entries knows", () => {
  const check = readFileSync(new URL("../../../../os/tools/desktop-entries-check", import.meta.url), "utf8");
  const [key, value] = opensReadOnly({ opensReadOnly: true })[0].split("=");
  assert.match(check, new RegExp(`^OWN_KEYS = \\{.*"${key}": \\([^)]*"${value}"`, "m"));
});

test("a field that is none of the declaration's is refused, as a package refuses it, and nothing is written (T920)", () => {
  const dir = mkdtempSync(join(tmpdir(), "kit-files-"));
  const out = join(dir, "out");
  const made = (extra) => {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "preview", kit: { id: "com.rougeos.Preview", name: "Preview", opens: ["image/png"], ...extra } }));
    return writeServiceFiles(dir, out, { installed: "/usr/lib/rouge/apps/preview" });
  };
  try {
    for (const wrong of ["opensReadonly", "OpensReadOnly", "permission"]) {
      assert.throws(() => made({ [wrong]: true }), new RegExp(`package\\.json: kit\\.${wrong} is not a field of the declaration \\(id, name, .*opensReadOnly, helper, permissions, playsSound, usesAppsService, usesEnvironmentSessions, hasSettings\\)$`));
      assert.ok(!existsSync(out), wrong);
    }
    assert.throws(() => made({ helper: { name: "reader", purpose: "Reads" } }), /kit\.helper: only a package carries a helper yet/);
    assert.ok(!existsSync(out));
    made({ opensReadOnly: true });
    assert.match(readFileSync(join(out, "applications/com.rougeos.Preview.desktop"), "utf8"), /^X-Rouge-OpensReadOnly=true$/m);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("an app's icon is written where a desktop looks for it, and its entry names it; an app with none has neither (T869)", () => {
  const dir = mkdtempSync(join(tmpdir(), "kit-files-"));
  const made = (out, icon, drawing) => {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "notes", kit: { id: "com.rougeos.Notes", name: "Notes", icon } }));
    rmSync(join(dir, "art"), { recursive: true, force: true });
    mkdirSync(join(dir, "art"));
    if (drawing !== undefined) writeFileSync(join(dir, "art", "notes.svg"), drawing);
    return writeServiceFiles(dir, join(dir, out), { installed: "/usr/lib/rouge/apps/notes" });
  };
  const entry = "applications/com.rougeos.Notes.desktop";
  const at = "icons/hicolor/scalable/apps/com.rougeos.Notes.svg";
  const square = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><!-- é --></svg>\r\n';
  try {
    const plain = made("plain");
    assert.equal(plain.length, 3);
    assert.doesNotMatch(readFileSync(join(dir, "plain", entry), "utf8"), /^Icon=/m);
    assert.ok(!existsSync(join(dir, "plain", "icons")));

    assert.deepEqual(made("drawn", "art/notes.svg", square), [...plain, at]);
    assert.equal(readFileSync(join(dir, "drawn", at), "utf8"), square);
    // The entry names it by the app's id, and nothing else in the three files is another.
    assert.equal(readFileSync(join(dir, "drawn", entry), "utf8").replace("Name=Notes\nIcon=com.rougeos.Notes\n", "Name=Notes\n"), readFileSync(join(dir, "plain", entry), "utf8"));
    for (const path of plain.slice(1)) assert.deepEqual(readFileSync(join(dir, "drawn", path)), readFileSync(join(dir, "plain", path)), path);

    for (const [drawing, why] of [
      [undefined, /kit\.icon: art\/notes\.svg is not there$/],
      ["<html></html>", /kit\.icon: art\/notes\.svg is not an SVG drawing$/],
      ['<svg viewBox="0 0 8 9"></svg>', /kit\.icon: art\/notes\.svg is not square/],
    ]) {
      assert.throws(() => made("refused", "art/notes.svg", drawing), why);
      assert.ok(!existsSync(join(dir, "refused")), String(why));
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("each of our apps has the drawing of its icon that kit/design/app-icons holds (T224)", () => {
  // The set is where an icon is drawn and judged beside the others. An app needs the file in its own
  // folder, so it has a copy: this is what keeps the two the same.
  const compared = [];
  for (const folder of readdirSync(APPS)) {
    const file = join(APPS, folder, "package.json");
    const { id, icon } = (existsSync(file) && JSON.parse(readFileSync(file, "utf8")).kit) || {};
    const drawn = join(KIT, "design", "app-icons", `${id}.svg`);
    if (!icon || !existsSync(drawn)) continue;
    compared.push(id);
    assert.ok(readFileSync(join(APPS, folder, icon)).equals(readFileSync(drawn)), `apps/${folder}/${icon} is not kit/design/app-icons/${id}.svg: change the drawing there, and copy it over the app's`);
  }
  assert.ok(compared.includes("com.rougeos.Files"), String(compared));
});

test("the links an app takes are in its desktop entry's MimeType, and its Exec takes addresses (T646, T1315)", () => {
  const entry = (more) => serviceFiles({ id: "com.rougeos.Settings", name: "Settings", links: ["rouge-settings"], ...more }, { installed: "/a" })["applications/com.rougeos.Settings.desktop"];
  assert.match(entry(), /^MimeType=x-scheme-handler\/rouge-settings;$/m);
  assert.match(entry(), /^Exec=\/usr\/bin\/kit-react start --app \/a --bundle \/a\/dist\/app\.mjs --uris %U$/m);
  const both = entry({ opens: ["inode/directory"] });
  assert.match(both, /^MimeType=inode\/directory;x-scheme-handler\/rouge-settings;$/m);
  assert.match(both, /^Exec=.* --uris %U$/m);
  assert.doesNotMatch(entry({ links: [] }), /MimeType/);
});

test("no app's unit has a start limit, and only a kept app's is started again, more and more slowly (T693)", () => {
  const sections = (decl) => Object.fromEntries(serviceFiles(decl, { installed: "/a" })[`systemd/user/app-${decl.id}.service`].split(/^\[/m).slice(1).map((s) => [s.slice(0, s.indexOf("]")), s]));
  const kept = sections({ id: "com.rougeos.Files", runsWithoutWindow: true });
  const other = sections({ id: "com.rougeos.Tasks" });
  // Each key in the section systemd reads it from: elsewhere it is ignored, with a line in the log.
  for (const unit of [kept, other]) {
    assert.match(unit.Unit, /^StartLimitIntervalSec=0$/m);
    assert.doesNotMatch(unit.Unit + unit.Service, /StartLimitBurst/);
  }
  // And only a kept app's follows the graphical session (T574).
  for (const line of ["After=graphical-session.target", "PartOf=graphical-session.target"]) assert.match(kept.Unit, new RegExp(`^${line}$`, "m"));
  assert.doesNotMatch(other.Unit + other.Service, /graphical-session/);
  for (const line of ["Restart=on-failure", "RestartSec=1", "RestartSteps=5", "RestartMaxDelaySec=30s"]) assert.match(kept.Service, new RegExp(`^${line}$`, "m"));
  assert.doesNotMatch(other.Service, /^Restart/m);
});

test("kit.usesAppsService writes nothing: an app of the image has no sandbox to ask", () => {
  const decl = { id: "com.rougeos.Software", name: "Software" };
  const at = { installed: "/usr/lib/rouge/apps/software" };
  assert.deepEqual(serviceFiles({ ...decl, usesAppsService: true }, at), serviceFiles(decl, at));
});

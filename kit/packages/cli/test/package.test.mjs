// kit-react package (node/package.mjs, T656): what the folder of an app's Flatpak holds, that the
// same input gives the same bytes, and each refusal by a case that causes it. That Flatpak's own
// `build-export` takes the folder is seen where the base system builds a package from it (T245).
import { test, after } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, cpSync, existsSync, lstatSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { build } from "esbuild";
import { APPS, createApp, KIT, TEMPLATE } from "../node/create.mjs";
import { DECLARED_FIELDS, readDeclaration, reasonId } from "../node/declaration.mjs";
import { extract } from "../node/catalogs.mjs";
import { checkPackage, licensesOf, packageApp, programProblem, readFramework } from "../node/package.mjs";

mkdirSync(join(KIT, "tests", "run"), { recursive: true });
const ROOT = mkdtempSync(join(KIT, "tests", "run", "package-"));
after(() => rmSync(ROOT, { recursive: true, force: true }));

const SAID = { extension: "com.example.Platform.Kit", branch: "0123456789ab-26.08", platform: "26.08", directory: "lib/kit", libraries: "lib", start: "bin/kit-run", app_branch: "stable" };
let count = 0;
const fresh = (name) => join(ROOT, `${name}-${++count}`);
const frameworkFile = (said) => {
  const file = `${fresh("framework")}.json`;
  writeFileSync(file, JSON.stringify(said));
  return file;
};
const FRAMEWORK = frameworkFile(SAID);

/** A new app from the template, its package.json changed by `change`. */
const app = (change = () => {}) => {
  const dir = createApp({ folder: fresh("app"), id: "com.rougeos.Sample", name: "Sample" });
  const file = join(dir, "package.json");
  const pkg = JSON.parse(readFileSync(file, "utf8"));
  change(pkg);
  writeFileSync(file, JSON.stringify(pkg, null, 2));
  return dir;
};
const packaged = async (dir, arch = "x86_64", framework = FRAMEWORK) => {
  const out = fresh("out");
  await packageApp({ dir, out, framework, arch });
  return out;
};
/** Everything a package is: each entry's path, kind, mode and bytes. */
const contents = (out) => {
  const all = {};
  const go = (dir) => {
    for (const name of readdirSync(dir)) {
      const at = join(dir, name);
      const stat = lstatSync(at);
      all[relative(out, at)] = `${(stat.mode & 0o7777).toString(8)} ${stat.isDirectory() ? "folder" : readFileSync(at).toString("base64")}`;
      if (stat.isDirectory()) go(at);
    }
  };
  go(out);
  return all;
};
const read = (out, path) => readFileSync(join(out, path), "utf8");

const INTERFACE = JSON.parse(readFileSync(join(KIT, "packages/cli/interface/version.json"), "utf8")).version;
const SAMPLE = app();
const PACKAGE = await packaged(SAMPLE);

test("the package is the declaration, in the layout flatpak build-export reads", () => {
  assert.deepEqual(readdirSync(PACKAGE).sort(), ["branch", "export", "files", "metadata"]);
  assert.equal(read(PACKAGE, "branch"), "stable\n");
  assert.equal(read(PACKAGE, "metadata"), `[Application]
name=com.rougeos.Sample
runtime=org.freedesktop.Platform/x86_64/26.08
sdk=org.freedesktop.Sdk/x86_64/26.08
command=start

[Context]
sockets=wayland;
devices=dri;

[Session Bus Policy]
com.rougeos.Menus=see

[Extension com.example.Platform.Kit]
directory=lib/kit
version=0123456789ab-26.08
add-ld-path=lib
no-autodownload=false
autodelete=false

[X-Rouge]
follows-shortcut-key=true

[Rouge Framework]
needs=${INTERFACE}
`);
  assert.equal(read(PACKAGE, "files/bin/start"), `#!/bin/sh\nexec /app/lib/kit/bin/kit-run /app/lib/app "$@"\n`);
  assert.deepEqual(readdirSync(join(PACKAGE, "files/lib/kit")), []);
  assert.deepEqual(readFileSync(join(PACKAGE, "files/lib/app/package.json")), readFileSync(join(SAMPLE, "package.json")));
  assert.deepEqual(readFileSync(join(PACKAGE, "export/share/icons/hicolor/scalable/apps/com.rougeos.Sample.svg")), readFileSync(join(TEMPLATE, "icon.svg")));
  const { summary, description } = readDeclaration(SAMPLE);
  assert.equal(read(PACKAGE, "export/share/applications/com.rougeos.Sample.desktop"), `[Desktop Entry]\nType=Application\nName=Sample\nComment=${summary}\nIcon=com.rougeos.Sample\nExec=start\n`);
  assert.match(read(PACKAGE, "export/share/metainfo/com.rougeos.Sample.metainfo.xml"), new RegExp(`<summary>${summary}</summary>\n  <description>\n    <p>${description}</p>\n  </description>`));
  assert.deepEqual(readdirSync(join(PACKAGE, "files/share/licenses/com.rougeos.Sample")).sort(), ["icons", "kit", "react", "react-reconciler", "scheduler", "tiwi"]);
});

test("the same input gives the same bytes, whatever the umask and the folder, and the architecture changes metadata alone", async () => {
  const before = process.umask(0o077);
  let again;
  try { again = await packaged(SAMPLE); } finally { process.umask(before); }
  assert.deepEqual(contents(again), contents(PACKAGE));
  // The same app in another folder: a compiled style was once named after its module's whole path.
  assert.deepEqual(contents(await packaged(app())), contents(PACKAGE));

  const other = await packaged(SAMPLE, "aarch64");
  const [a, b] = [contents(PACKAGE), contents(other)];
  assert.deepEqual(Object.keys(b), Object.keys(a));
  assert.deepEqual(Object.keys(a).filter((path) => a[path] !== b[path]), ["metadata"]);
  assert.equal(read(other, "metadata"), read(PACKAGE, "metadata").replaceAll("/x86_64/", "/aarch64/"));
  // Nothing of the machine is in it.
  for (const path of Object.keys(a)) if (lstatSync(join(PACKAGE, path)).isFile()) assert.ok(!read(PACKAGE, path).includes(dirname(KIT)), path);
});

test("Files, a real app: the kinds it opens are in its entry", async () => {
  const out = await packaged(join(APPS, "files"));
  const entry = read(out, "export/share/applications/com.rougeos.Files.desktop");
  assert.match(entry, /^Exec=start --files %F$/m);
  assert.match(entry, /^MimeType=inode\/directory;$/m);
  assert.doesNotMatch(entry, /DBusActivatable/);
});

test("a viewer's entry says that it only shows files, under its own id and a trial's, on both architectures (D239, T920)", async () => {
  const kinds = ["image/png", "application/pdf"];
  const [viewer, editor] = [true, undefined].map((opensReadOnly) => app((pkg) => { Object.assign(pkg.kit, { opens: kinds, opensReadOnly }); }));
  for (const arch of ["x86_64", "aarch64"]) {
    for (const id of [undefined, "org.example.SampleTrial"]) {
      const [says, without] = await Promise.all([viewer, editor].map(async (dir) => {
        const out = fresh("out");
        await packageApp({ dir, out, framework: FRAMEWORK, arch, id });
        return [read(out, `export/share/applications/${id ?? "com.rougeos.Sample"}.desktop`), read(out, "metadata")];
      }));
      assert.match(says[0], /^Exec=start --files %F\nMimeType=image\/png;application\/pdf;\nX-Rouge-OpensReadOnly=true$/m);
      assert.equal(says[0].replace("X-Rouge-OpensReadOnly=true\n", ""), without[0]);
      // The tag, which an installed Flatpak's entry keeps: it drops the line.
      assert.match(says[1], /^command=start\ntags=opens-read-only;\n\n\[Context\]$/m);
      assert.equal(says[1].replace("tags=opens-read-only;\n", ""), without[1]);
    }
  }
});

test("texts are escaped as each file writes them, and an app's translations are carried", async () => {
  const dir = app((pkg) => { pkg.kit.name = "Cut & <Paste>"; pkg.kit.summary = "A \\ and an &"; pkg.kit.description = "1 < 2 & 3."; });
  mkdirSync(join(dir, "locales"));
  writeFileSync(join(dir, "locales", "pt-BR.json"), '{ "language": "pt-BR", "messages": {} }');
  const out = await packaged(dir);
  assert.match(read(out, "export/share/applications/com.rougeos.Sample.desktop"), /^Name=Cut & <Paste>\nComment=A \\\\ and an &$/m);
  const info = read(out, "export/share/metainfo/com.rougeos.Sample.metainfo.xml");
  assert.match(info, /<name>Cut &amp; &lt;Paste&gt;<\/name>/);
  assert.match(info, /<summary>A \\ and an &amp;<\/summary>/);
  assert.match(info, /<p>1 &lt; 2 &amp; 3\.<\/p>/);
  const compiled = JSON.parse(read(out, "files/lib/app/dist/app.locales/pt-BR.json"));
  assert.equal(compiled.language, "pt-BR");
  assert.equal(compiled.isDeclared, false);
  assert.equal(existsSync(join(out, "files/lib/app/locales")), false, "the source files stay out");
});

test("a declaration that cannot be packaged is refused, and nothing is written", async () => {
  const locale = (name, text) => (dir) => { mkdirSync(join(dir, "locales")); writeFileSync(join(dir, "locales", name), text); };
  const refused = [
    [(p) => { delete p.kit.id; }, /kit\.id is missing/],
    [(p) => { p.kit.id = "sample"; }, /not an application id/],
    [(p) => { p.kit.id = "com.rougeos.Sample.Devel"; }, /com\.rougeos\.Sample\.Devel: an id of ours has exactly three parts/],
    [(p) => { p.kit.id = "com.rougeos.test.Sample"; }, /an id of ours has exactly three parts/],
    [(p) => { p.kit.colour = "red"; }, /kit\.colour is not a field of the declaration/],
    [(p) => { p.kit.opensReadonly = true; }, /kit\.opensReadonly is not a field of the declaration/],
    [(p) => { p.kit.opensReadOnly = "true"; }, /kit\.opensReadOnly must be true or false/],
    [(p) => { p.kit.permissions = ["network"]; }, /kit\.permissions must be an object/],
    [(p) => { p.kit.permissions = { network: { reason: "To sync" } }; }, /kit\.permissions\.network: no permission has this name; the names are microphone, camera, files, notifications, location/],
    [(p) => { p.kit.permissions = { microphone: "To record" }; }, /kit\.permissions\.microphone must be \{ "reason"/],
    [(p) => { p.kit.permissions = { microphone: {} }; }, /kit\.permissions\.microphone must be \{ "reason"/],
    [(p) => { p.kit.permissions = { camera: { reason: "To film", isAlways: true } }; }, /kit\.permissions\.camera has a field other than reason: isAlways/],
    ...[
      ["  ", /it is empty/],
      ["To record\nName=x", /it holds a line break or another control character/],
      ["To record\u2028", /it holds a line break/],
      ["To record\ttoo", /control character/],
      ["To \u202Erecord", /overrides the direction/],
      ["To \u2067record", /overrides the direction/],
      ["a".repeat(121), /it is 121 characters, over 120/],
    ].map(([reason, why]) => [(p) => { p.kit.permissions = { microphone: { reason } }; }, why]),
    [(p) => { Object.assign(p.kit, { languages: ["en", "ja"], permissions: { files: { reason: "To open them" } } }); }, /kit\.languages: ja has no name in the package's metadata yet/],
    [(p) => { p.kit = { id: p.kit.id, name: "Sample", hasWindow: false }; }, /a piece of the desktop/],
    [(p) => { Object.assign(p.kit, { id: "com.rougeos.Settings", links: ["rouge-settings"] }); }, /kit\.links: a link reaches an app that ships in the image/],
    [(p) => { delete p.kit.name; }, /kit\.name is missing/],
    [(p) => { p.kit.name = "Sample\nExec=sh"; }, /kit\.name holds a line break/],
    [(p) => { delete p.kit.summary; }, /kit\.summary is missing/],
    [(p) => { p.kit.summary = "a\nb"; }, /kit\.summary holds a line break/],
    [(p) => { p.kit.summary = " "; }, /kit\.summary is missing/],
    [(p) => { delete p.kit.description; }, /kit\.description is missing/],
    [(p) => { p.kit.description = "a\nb"; }, /kit\.description holds a line break/],
    [(p) => { p.kit.description = ["a"]; }, /kit\.description must be a string/],
    [(p) => { delete p.license; }, /license is missing/],
    [(p) => { delete p.kit.icon; }, /kit\.icon is missing/],
    [(p) => { p.kit.icon = "other.svg"; }, /other\.svg is not there/],
    [(p) => { p.kit.icon = "../icon.svg"; }, /kit\.icon must be the path/],
    [(p) => { p.kit.icon = "icon.png"; }, /kit\.icon must be the path/],
    [() => {}, /icon\.svg is not an SVG/, (dir) => writeFileSync(join(dir, "icon.svg"), "<html></html>")],
    ...['width="128" height="64"', 'viewBox="0 0 128 64"', 'width="64" height="64" viewBox="0 0 128 64"', 'width="64"', ""].map((size) =>
      [() => {}, /icon\.svg is not square/, (dir) => writeFileSync(join(dir, "icon.svg"), `<svg xmlns="http://www.w3.org/2000/svg" ${size}></svg>`)]),
    [() => {}, /outside the app's folder/, (dir) => { rmSync(join(dir, "icon.svg")); symlinkSync(join(TEMPLATE, "icon.svg"), join(dir, "icon.svg")); }],
    [() => {}, /french\.txt: it is not <language>\.json/, locale("french.txt", "{}")],
    [() => {}, /fr\.json: it is not JSON/, locale("fr.json", "{")],
    [() => {}, /fr\.json: it has no "messages"/, locale("fr.json", "{}")],
  ];
  for (const [change, why, touch] of refused) {
    const dir = app(change);
    touch?.(dir);
    const out = fresh("out");
    await assert.rejects(packageApp({ dir, out, framework: FRAMEWORK, arch: "x86_64" }), why);
    assert.ok(!existsSync(out), `${why}: ${out} was left behind`);
  }
});

test("an id of another author's may have more than three parts", async () => {
  for (const id of ["io.github.someone.App", "com.rougeosx.some.App"]) {
    const out = fresh("out");
    await packageApp({ dir: app((p) => { p.kit.id = id; }), out, framework: FRAMEWORK, arch: "x86_64" });
    assert.match(read(out, "metadata"), new RegExp(`^name=${id.replaceAll(".", "\\.")}$`, "m"));
  }
});

test("a trial build takes another id, every name of the app follows it, and its name says that it is a trial", async () => {
  const id = "org.example.SampleTrial";
  const out = fresh("out");
  assert.equal(await packageApp({ dir: SAMPLE, out, framework: FRAMEWORK, arch: "x86_64", id }), id);
  // What the start reads its bus name, its window's id and title, and its folders from: the declaration.
  const [own, trial] = [SAMPLE, join(out, "files/lib/app")].map((dir) => JSON.parse(readFileSync(join(dir, "package.json"), "utf8")));
  assert.deepEqual(trial, { ...own, kit: { ...own.kit, id, name: "Sample (Trial)" } });
  assert.equal(readDeclaration(join(out, "files/lib/app")).id, id);
  assert.match(read(out, `export/share/applications/${id}.desktop`), /^Name=Sample \(Trial\)$/m);
  assert.match(read(out, `export/share/metainfo/${id}.metainfo.xml`), /<name>Sample \(Trial\)<\/name>/);
  // The same package but for the id and that word: in the paths and in the text, nowhere the app's own id.
  const swap = (s) => s.replaceAll("com.rougeos.Sample", id);
  const [a, b] = [contents(PACKAGE), contents(out)];
  assert.deepEqual(Object.keys(b).sort(), Object.keys(a).map(swap).sort());
  for (const path of Object.keys(a)) {
    if (!lstatSync(join(PACKAGE, path)).isFile() || path === "files/lib/app/package.json") continue;
    assert.equal(read(out, swap(path)).replace(" (Trial)", ""), swap(read(PACKAGE, path)), path);
  }
  for (const path of Object.keys(b)) if (lstatSync(join(out, path)).isFile()) assert.ok(!read(out, path).includes("com.rougeos.Sample"), path);
  // The app's own folder is as it was, and the check knows which id it looks for.
  assert.equal(readDeclaration(SAMPLE).id, "com.rougeos.Sample");
  const framework = readFramework(FRAMEWORK);
  assert.throws(() => checkPackage({ dir: SAMPLE, out, framework, arch: "x86_64" }), /names the app org\.example\.SampleTrial, not com\.rougeos\.Sample/);
});

test("a trial build under an id of ours, or one that is no id, is refused, and nothing is written", async () => {
  for (const [id, why] of [["com.rougeos.SampleTrial", /outside com\.rougeos/], ["com.rougeos.Sample.Devel", /outside com\.rougeos/], ["Sample", /fewer than three/], ["", /not a string/]]) {
    const out = fresh("out");
    await assert.rejects(packageApp({ dir: SAMPLE, out, framework: FRAMEWORK, arch: "x86_64", id }), why);
    assert.ok(!existsSync(out), id);
  }
  // `--id` with nothing after it is a mistake, never the app's own id.
  const cut = fresh("out");
  const ran = spawnSync(process.execPath, [join(KIT, "packages/cli/node/cli.mjs"), "package", "--framework", FRAMEWORK, "--arch", "x86_64", "--out", cut, "--id"], { cwd: SAMPLE, encoding: "utf8" });
  assert.equal(ran.status, 1);
  assert.match(ran.stderr, /kit-react package: --id /);
  assert.ok(!existsSync(cut));
  // Only the namespace itself is ours, not every id that begins with the same letters.
  const out = fresh("out");
  assert.equal(await packageApp({ dir: SAMPLE, out, framework: FRAMEWORK, arch: "x86_64", id: "com.rougeostrial.Sample" }), "com.rougeostrial.Sample");
});

/** The head of a program as a linker writes it: enough for what is read of one. */
const program = ({ machine = 62, loader = "/lib64/ld-linux-x86-64.so.2", segment = 3 } = {}) => {
  const named = Buffer.from(`${loader}\0`, "latin1");
  const bytes = Buffer.alloc(64 + 2 * 56);
  bytes.set([0x7f, 0x45, 0x4c, 0x46, 2, 1, 1]);
  bytes.writeUInt16LE(3, 16);
  bytes.writeUInt16LE(machine, 18);
  bytes.writeBigUInt64LE(64n, 32);
  bytes.writeUInt16LE(56, 54);
  bytes.writeUInt16LE(2, 56);
  bytes.writeUInt32LE(6, 64); // the table itself comes first, as in a real one
  bytes.writeUInt32LE(segment, 64 + 56);
  bytes.writeBigUInt64LE(BigInt(bytes.length), 64 + 56 + 8);
  bytes.writeBigUInt64LE(BigInt(named.length), 64 + 56 + 32);
  return Buffer.concat([bytes, named]);
};
const PROGRAMS = { x86_64: program(), aarch64: program({ machine: 183, loader: "/lib/ld-linux-aarch64.so.1" }) };
const HELPER = "files/lib/app/bin/catalog-reader";
const HELPER_LICENSES = "files/share/licenses/com.rougeos.Sample/catalog-reader";
const withHelper = (change = () => {}) => app((p) => { p.kit.helper = { name: "catalog-reader", purpose: "Reads the catalog of apps" }; change(p); });
/** The program and its licenses, as the base system's element hands them over. */
const handed = (bytes = PROGRAMS.x86_64) => {
  const dir = fresh("handed");
  mkdirSync(join(dir, "licenses/crates/some-crate-1.0.0"), { recursive: true });
  writeFileSync(join(dir, "licenses/LICENSE"), "ours");
  writeFileSync(join(dir, "licenses/crates/some-crate-1.0.0/LICENSE-MIT"), "theirs");
  writeFileSync(join(dir, "reader"), bytes);
  return { helper: join(dir, "reader"), helperLicenses: join(dir, "licenses") };
};

test("a declared helper is carried as it is, with its licenses, and nothing else of the package changes", async () => {
  const dir = withHelper();
  for (const arch of ["x86_64", "aarch64"]) {
    const out = fresh("out");
    const given = handed(PROGRAMS[arch]);
    // Whatever modes it comes with, setuid too: ours are written.
    chmodSync(given.helper, 0o4711);
    await packageApp({ dir, out, framework: FRAMEWORK, arch, ...given });
    const [a, b] = [contents(await packaged(SAMPLE, arch)), contents(out)];
    assert.equal(b[HELPER], `755 ${PROGRAMS[arch].toString("base64")}`);
    assert.equal(b[`${HELPER_LICENSES}/crates/some-crate-1.0.0/LICENSE-MIT`], `644 ${Buffer.from("theirs").toString("base64")}`);
    const more = ["files/lib/app/bin", HELPER, HELPER_LICENSES, ...["LICENSE", "crates", "crates/some-crate-1.0.0", "crates/some-crate-1.0.0/LICENSE-MIT"].map((p) => `${HELPER_LICENSES}/${p}`)];
    assert.deepEqual(Object.keys(b).filter((path) => !(path in a)).sort(), more.sort());
    assert.deepEqual(Object.keys(a).filter((path) => a[path] !== b[path]), ["files/lib/app/package.json"]);
  }
});

test("the command takes the helper, and a trial build carries it too", () => {
  const dir = withHelper();
  const given = handed();
  const run = (...args) => spawnSync(process.execPath, [join(KIT, "packages/cli/node/cli.mjs"), "package", "--framework", FRAMEWORK, "--arch", "x86_64", ...args], { cwd: dir, encoding: "utf8" });
  const out = fresh("out");
  const ran = run("--out", out, "--id", "org.example.SampleTrial", "--helper", given.helper, "--helper-licenses", given.helperLicenses);
  assert.equal(ran.status, 0, ran.stderr);
  assert.ok(existsSync(join(out, HELPER)));
  assert.equal(read(out, "files/share/licenses/org.example.SampleTrial/catalog-reader/LICENSE"), "ours");
  assert.match(run("--out", fresh("out"), "--helper-licenses", given.helperLicenses, "--helper").stderr, /--helper FILE is missing/);
});

test("a helper that is not the declared one, or no program for the architecture, is refused, and nothing is written", async () => {
  const licenses = handed().helperLicenses;
  const empty = fresh("empty");
  mkdirSync(join(empty, "crates"), { recursive: true });
  const linked = fresh("linked");
  mkdirSync(linked);
  symlinkSync("/etc/passwd", join(linked, "LICENSE"));
  const link = fresh("link");
  symlinkSync(handed().helper, link);
  const cases = [
    [SAMPLE, handed(), /the app declares no helper/],
    [SAMPLE, { helper: "" }, /the app declares no helper/],
    [withHelper(), {}, /--helper FILE is missing: the program catalog-reader/],
    [withHelper(), { helper: handed().helper }, /--helper-licenses DIR is missing/],
    [withHelper(), { helper: join(ROOT, "none"), helperLicenses: licenses }, /ENOENT/],
    [withHelper(), { helper: licenses, helperLicenses: licenses }, /is not a plain file/],
    [withHelper(), { helper: link, helperLicenses: licenses }, /is not a plain file/],
    [withHelper(), { ...handed(), helperLicenses: empty }, /catalog-reader\/ holds no license of the helper/],
    [withHelper(), { ...handed(), helperLicenses: linked }, /LICENSE is not a plain file/],
    [withHelper(), handed(PROGRAMS.aarch64), /bin\/catalog-reader: it is built for aarch64, not x86_64/],
    [withHelper(), handed(Buffer.from("#!/bin/sh\n".padEnd(100, "#"))), /bin\/catalog-reader: it is not a compiled program/],
    [withHelper((p) => { p.kit.helper.name = "react"; }), handed(), /kit\.helper\.name react is the name of a package in the bundle/],
  ];
  for (const [dir, given, why] of cases) {
    const out = fresh("out");
    await assert.rejects(packageApp({ dir, out, framework: FRAMEWORK, arch: "x86_64", ...given }), why);
    assert.ok(!existsSync(out), `${why}: ${out} was left behind`);
  }
});

test("a program is told from what is none, for both architectures", () => {
  for (const [arch, other] of [["x86_64", "aarch64"], ["aarch64", "x86_64"]]) {
    const [own, machine] = [PROGRAMS[arch], PROGRAMS[arch].readUInt16LE(18)];
    assert.equal(programProblem(own, arch), undefined);
    assert.match(programProblem(PROGRAMS[other], arch), new RegExp(`built for ${other}, not ${arch}`));
    assert.match(programProblem(program({ machine: 243 }), arch), /another processor \(243\)/);
    assert.match(programProblem(program({ machine, segment: 1 }), arch), /a library, or a program linked/);
    assert.match(programProblem(program({ machine, loader: "/lib/ld-musl.so.1" }), arch), /the loader "\/lib\/ld-musl\.so\.1"/);
    assert.match(programProblem(own.subarray(0, 100), arch), /cut short/);
    for (const none of [Buffer.alloc(0), own.subarray(0, 63), Buffer.from([0xcf, 0xfa, 0xed, 0xfe, ...Buffer.alloc(80)])]) assert.match(programProblem(none, arch), /not a compiled program for Linux/);
    const small = Buffer.from(own);
    small[4] = 1;
    assert.match(programProblem(small, arch), /64 bits/);
  }
});

test("the check refuses a second program and a helper changed after it was written", async () => {
  const dir = withHelper();
  const made = fresh("out");
  await packageApp({ dir, out: made, framework: FRAMEWORK, arch: "x86_64", ...handed() });
  const check = (out) => checkPackage({ dir, out, framework: SAID, arch: "x86_64" });
  check(made);
  for (const [spoil, why] of [
    [(out) => cpSync(join(out, HELPER), join(out, "files/lib/app/bin/other")), /bin\/other is a file outside the layout/],
    [(out) => chmodSync(join(out, HELPER), 0o4755), /catalog-reader has the mode 4755, not 755/],
    [(out) => chmodSync(join(out, HELPER), 0o644), /catalog-reader has the mode 644, not 755/],
    [(out) => rmSync(join(out, HELPER)), /catalog-reader is missing/],
    [(out) => writeFileSync(join(out, HELPER), PROGRAMS.aarch64), /built for aarch64/],
  ]) {
    const out = fresh("spoiled");
    cpSync(made, out, { recursive: true });
    spoil(out);
    assert.throws(() => check(out), why);
  }
});

test("the command's own arguments are refused, each with its reason", async () => {
  const give = (args) => packageApp({ dir: SAMPLE, out: fresh("out"), framework: FRAMEWORK, arch: "x86_64", ...args });
  await assert.rejects(give({ arch: undefined }), /--arch : name one of x86_64, aarch64/);
  await assert.rejects(give({ arch: "arm64" }), /--arch arm64/);
  await assert.rejects(give({ out: undefined }), /--out DIR is missing/);
  await assert.rejects(give({ out: PACKAGE }), /exists/);
  await assert.rejects(give({ framework: undefined }), /--framework FILE is missing/);
  await assert.rejects(give({ framework: join(ROOT, "none.json") }), /ENOENT/);
  for (const key of Object.keys(SAID)) {
    assert.throws(() => readFramework(frameworkFile({ ...SAID, [key]: undefined })), new RegExp(`"${key}" is missing`));
    assert.throws(() => readFramework(frameworkFile({ ...SAID, [key]: "a b;c" })), new RegExp(`"${key}" is not valid`));
  }
  assert.throws(() => readFramework(frameworkFile({ ...SAID, directory: "../kit" })), /"directory" is not valid/);
  for (const directory of ["lib", "lib/app", "lib/app/kit"]) assert.throws(() => readFramework(frameworkFile({ ...SAID, directory })), /cover the app's own files/);
});

test("the check refuses a package that is not what the declaration gives, each by a case", () => {
  const entry = "export/share/applications/com.rougeos.Sample.desktop";
  const info = "export/share/metainfo/com.rougeos.Sample.metainfo.xml";
  const swap = (path, from, to) => (out) => {
    const text = read(out, path);
    assert.ok(text.includes(from), `${path} holds ${from}`);
    writeFileSync(join(out, path), text.replace(from, to));
  };
  const cases = [
    ["another id in metadata", swap("metadata", "name=com.rougeos.Sample", "name=com.rougeos.Other"), /metadata names the app com\.rougeos\.Other/],
    ["another id in the entry", swap(entry, "Icon=com.rougeos.Sample", "Icon=com.rougeos.Other"), /\.desktop names the app com\.rougeos\.Other/],
    ["another id in the metainfo", swap(info, "<id>com.rougeos.Sample<", "<id>com.rougeos.Other<"), /metainfo\.xml names the app com\.rougeos\.Other/],
    ["another id in package.json", swap("files/lib/app/package.json", '"com.rougeos.Sample"', '"com.rougeos.Other"'), /package\.json names the app com\.rougeos\.Other/],
    ["one more permission", swap("metadata", "sockets=wayland;", "sockets=wayland;session-bus;"), /metadata is not what the declaration gives/],
    ["a call to the desktop's reader of menus", swap("metadata", "com.rougeos.Menus=see", "com.rougeos.Menus=talk"), /metadata is not what the declaration gives/],
    ["a later interface than the bundle's", swap("metadata", `needs=${INTERFACE}`, "needs=9.9"), new RegExp(`needs the interface 9\\.9, and its bundle was built for ${INTERFACE.replace(".", "\\.")}`)],
    ["no word of the interface", swap("metadata", `needs=${INTERFACE}\n`, ""), /metadata does not say which interface the app needs/],
    ["a bundle of another interface", swap("files/lib/app/dist/app.mjs", `// kit-interface ${INTERFACE}\n`, "// kit-interface 9.9\n"), /and its bundle was built for 9\.9/],
    ["a bundle that does not say", swap("files/lib/app/dist/app.mjs", `// kit-interface ${INTERFACE}\n`, ""), /app\.mjs does not say which framework interface/],
    ["another command", swap(entry, "Exec=start", "Exec=sh"), /\.desktop is not what/],
    ["a file outside the layout", (out) => { writeFileSync(join(out, "files/bin/extra"), ""); chmodSync(join(out, "files/bin/extra"), 0o644); }, /files\/bin\/extra is a file outside the layout/],
    ["a folder outside the layout", (out) => mkdirSync(join(out, "export/share/dbus-1")), /export\/share\/dbus-1 is a folder outside/],
    ["something where the framework is mounted", (out) => writeFileSync(join(out, "files/lib/kit/node"), ""), /files\/lib\/kit\/node is a file outside/],
    ["a link out of the folder", (out) => symlinkSync("/etc/passwd", join(out, "files/lib/app/link")), /files\/lib\/app\/link is a link/],
    ["a setuid file", (out) => chmodSync(join(out, "files/bin/start"), 0o4755), /files\/bin\/start has the mode 4755, not 755/],
    ["a sticky folder", (out) => chmodSync(join(out, "files/lib"), 0o1755), /files\/lib has the mode 1755/],
    ["a file others may write", (out) => chmodSync(join(out, "metadata"), 0o666), /metadata has the mode 666, not 644/],
    ["no icon", (out) => rmSync(join(out, "export/share/icons/hicolor/scalable/apps/com.rougeos.Sample.svg")), /Sample\.svg is missing/],
    ["no bundle", (out) => rmSync(join(out, "files/lib/app/dist/app.mjs")), /app\.mjs is missing/],
    ["an empty bundle", (out) => writeFileSync(join(out, "files/lib/app/dist/app.mjs"), ""), /app\.mjs is empty/],
    ["no place for the framework", (out) => rmSync(join(out, "files/lib/kit"), { recursive: true }), /files\/lib\/kit is missing/],
    ["no license", (out) => rmSync(join(out, "files/share/licenses/com.rougeos.Sample"), { recursive: true }), /holds no license/],
  ];
  // A pipe, where the system makes one by a command.
  cases.push(["a pipe", (out) => assert.equal(spawnSync("mkfifo", [join(out, "files/lib/app/pipe")]).status, 0), /files\/lib\/app\/pipe is not a plain file/]);
  const check = (out) => checkPackage({ dir: SAMPLE, out, framework: SAID, arch: "x86_64" });
  check(PACKAGE);
  for (const [what, spoil, why] of cases) {
    const out = fresh("spoiled");
    cpSync(PACKAGE, out, { recursive: true });
    check(out);
    spoil(out);
    assert.throws(() => check(out), why, what);
  }
  assert.throws(() => checkPackage({ dir: SAMPLE, out: PACKAGE, framework: SAID, arch: "aarch64" }), /metadata is not what/);
});

test("kit.usesAppsService asks for the apps service's socket, to read, and for nothing else", async () => {
  const context = (out) => /\[Context\]\n([^[]*)\n\n/.exec(read(out, "metadata"))[1];
  const dir = app((pkg) => { pkg.kit.usesAppsService = true; });
  const out = await packaged(dir);
  assert.equal(context(out), "sockets=wayland;\ndevices=dri;\nfilesystems=xdg-run/rouge-apps/apps:ro;");
  assert.equal(context(PACKAGE), "sockets=wayland;\ndevices=dri;");
  checkPackage({ dir, out, framework: SAID, arch: "x86_64" });

  // The check holds the line to the declaration, both ways, and to its mode.
  const refused = (of, dirOf, from, to, what) => {
    const spoiled = fresh("spoiled");
    cpSync(of, spoiled, { recursive: true });
    const metadata = read(spoiled, "metadata");
    assert.ok(metadata.includes(from), from);
    writeFileSync(join(spoiled, "metadata"), metadata.replace(from, to));
    assert.throws(() => checkPackage({ dir: dirOf, out: spoiled, framework: SAID, arch: "x86_64" }), /metadata is not what the declaration gives/, what);
  };
  refused(PACKAGE, SAMPLE, "devices=dri;\n", "devices=dri;\nfilesystems=xdg-run/rouge-apps/apps:ro;\n", "asked by an app that does not declare it");
  refused(out, dir, "filesystems=xdg-run/rouge-apps/apps:ro;\n", "", "not asked by one that does");
  refused(out, dir, "apps:ro;", "apps;", "to write as well");

  // A trial build has an id outside our namespace: it neither asks nor says that it uses the service.
  const trial = fresh("out");
  await packageApp({ dir, out: trial, framework: FRAMEWORK, arch: "x86_64", id: "org.example.SampleTrial" });
  assert.equal(context(trial), "sockets=wayland;\ndevices=dri;");
  assert.equal(JSON.parse(read(trial, "files/lib/app/package.json")).kit.usesAppsService, undefined);
});

test("kit.usesEnvironmentSessions asks Terminal's one socket, to read, and for nothing else", async () => {
  const context = (out) => /\[Context\]\n([^[]*)\n\n/.exec(read(out, "metadata"))[1];
  const terminal = (also = {}) => app((pkg) => Object.assign(pkg.kit, { id: "com.rougeos.Terminal", usesEnvironmentSessions: true }, also));
  const dir = terminal();
  const out = await packaged(dir);
  assert.equal(context(out), "sockets=wayland;\ndevices=dri;\nfilesystems=xdg-run/rouge-environments/sessions.sock:ro;");
  checkPackage({ dir, out, framework: SAID, arch: "x86_64" });

  // The file and to read: neither its folder nor to write passes the check.
  for (const [to, what] of [["xdg-run/rouge-environments:ro;", "the folder"], ["xdg-run/rouge-environments/sessions.sock;", "to write as well"]]) {
    const spoiled = fresh("spoiled");
    cpSync(out, spoiled, { recursive: true });
    writeFileSync(join(spoiled, "metadata"), read(spoiled, "metadata").replace("xdg-run/rouge-environments/sessions.sock:ro;", to));
    assert.throws(() => checkPackage({ dir, out: spoiled, framework: SAID, arch: "x86_64" }), /metadata is not what the declaration gives/, what);
  }

  // With the apps service too, one line names both.
  assert.equal(context(await packaged(terminal({ usesAppsService: true }))),
    "sockets=wayland;\ndevices=dri;\nfilesystems=xdg-run/rouge-apps/apps:ro;xdg-run/rouge-environments/sessions.sock:ro;");

  const trial = fresh("out");
  await packageApp({ dir, out: trial, framework: FRAMEWORK, arch: "x86_64", id: "org.example.TerminalTrial" });
  assert.equal(context(trial), "sockets=wayland;\ndevices=dri;");
  assert.equal(JSON.parse(read(trial, "files/lib/app/package.json")).kit.usesEnvironmentSessions, undefined);
});

test("kit.hasSettings lets the sandbox call for the app's own page of Settings, and only then (D578)", async () => {
  const policy = (out) => /\[Session Bus Policy\]\n([^[]*)\n\n/.exec(read(out, "metadata"))[1];
  const dir = app((pkg) => { pkg.kit.hasSettings = true; });
  const out = await packaged(dir);
  assert.equal(policy(out), "com.rougeos.Menus=see\ncom.rougeos.AppSettings=talk");
  assert.equal(policy(PACKAGE), "com.rougeos.Menus=see");
  checkPackage({ dir, out, framework: SAID, arch: "x86_64" });

  const trial = fresh("out");
  await packageApp({ dir, out: trial, framework: FRAMEWORK, arch: "x86_64", id: "org.example.SampleTrial" });
  assert.equal(policy(trial), "com.rougeos.Menus=see");
  assert.equal(JSON.parse(read(trial, "files/lib/app/package.json")).kit.hasSettings, undefined);
});

test("kit.playsSound asks for the sound server's socket, and only then", async () => {
  const context = (out) => /\[Context\]\n([^[]*)\n\n/.exec(read(out, "metadata"))[1];
  const dir = app((pkg) => { pkg.kit.playsSound = true; });
  const out = await packaged(dir);
  assert.equal(context(out), "sockets=wayland;pulseaudio;\ndevices=dri;");
  assert.equal(context(PACKAGE), "sockets=wayland;\ndevices=dri;");
  checkPackage({ dir, out, framework: SAID, arch: "x86_64" });
  // An app that does not declare it may not ask.
  const spoiled = fresh("spoiled");
  cpSync(out, spoiled, { recursive: true });
  assert.throws(() => checkPackage({ dir: SAMPLE, out: spoiled, framework: SAID, arch: "x86_64" }), /metadata|package\.json/);
});

test("kit.usesNetwork shares the network, in Flatpak's own place; false changes no byte", async () => {
  const context = (out) => /\[Context\]\n([^[]*)\n\n/.exec(read(out, "metadata"))[1];
  assert.equal(context(PACKAGE), "sockets=wayland;\ndevices=dri;");
  const dir = app((pkg) => { pkg.kit.usesNetwork = true; });
  const out = await packaged(dir);
  // Flatpak writes [Context] as shared, sockets, devices, features, filesystems.
  assert.equal(context(out), "shared=network;\nsockets=wayland;\ndevices=dri;");
  checkPackage({ dir, out, framework: SAID, arch: "x86_64" });

  // The check holds the line to the declaration, both ways.
  const refused = (of, dirOf, from, to, what) => {
    const spoiled = fresh("spoiled");
    cpSync(of, spoiled, { recursive: true });
    const metadata = read(spoiled, "metadata");
    assert.ok(metadata.includes(from), from);
    writeFileSync(join(spoiled, "metadata"), metadata.replace(from, to));
    assert.throws(() => checkPackage({ dir: dirOf, out: spoiled, framework: SAID, arch: "x86_64" }), /metadata is not what the declaration gives/, what);
  };
  refused(PACKAGE, SAMPLE, "[Context]\n", "[Context]\nshared=network;\n", "shared by an app that does not declare it");
  refused(out, dir, "shared=network;\n", "", "not shared by one that does");

  // All that false changes is the app's own package.json, which the package carries as it is.
  const off = await packaged(app((pkg) => { pkg.kit.usesNetwork = false; }));
  const but = (of) => Object.entries(contents(of)).filter(([path]) => path !== "files/lib/app/package.json");
  assert.deepEqual(but(off), but(PACKAGE));

  // The network is every app's to declare (D190), so a trial build under another id keeps it.
  const trial = fresh("out");
  await packageApp({ dir, out: trial, framework: FRAMEWORK, arch: "x86_64", id: "org.example.SampleTrial" });
  assert.equal(context(trial), "shared=network;\nsockets=wayland;\ndevices=dri;");
});

test("code with no license stops the packaging: npm's own folder is not looked past", () => {
  const dir = join(fresh("npm"), "node_modules", "bare");
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, "index.js"), "");
  assert.throws(() => licensesOf([join(dir, "index.js")]), /the npm package bare has no license file/);
});

// The image's build writes these names into the notices, from a folder named as the build likes:
// the root is known by its lock file.
test("the repository's own license is named for the project, whatever its folder is called", () => {
  assert.deepEqual(Object.keys(licensesOf([join(dirname(KIT), "package.json")])), ["rouge/LICENSE"]);
});

test("every field a declaration is read for is in DECLARED_FIELDS", () => {
  const source = readFileSync(new URL("../node/declaration.mjs", import.meta.url), "utf8");
  const fields = new Set([...source.matchAll(/\bkit\.([a-zA-Z]+)\b(?= !== undefined)/g)].map((m) => m[1]));
  assert.ok(fields.size > 8);
  for (const f of fields) assert.ok(DECLARED_FIELDS.includes(f), f);
});

test("the image's launcher, bundled into one file, still starts without the build command beside it", async () => {
  // os/elements/kit/launcher.bst bundles cli.mjs as here and leaves build.mjs out: an import of it
  // at the top of any module would stop every app of the image.
  const outfile = join(fresh("launcher"), "kit-react.mjs");
  await build({ entryPoints: [join(KIT, "packages/cli/node/cli.mjs")], bundle: true, platform: "node", format: "esm", target: "es2023", external: ["./build.mjs"], logLevel: "error", outfile });
  const r = spawnSync(process.execPath, [outfile, "nothing"], { encoding: "utf8" });
  assert.equal(r.status, 2, r.stderr);
  assert.match(r.stderr, /^usage: kit-react/);
});

const WITH_ENGINE = { ...SAID, web_engine: "com.example.Platform.Web", web_engine_branch: "1-26.08", web_engine_directory: "lib/web-engine" };
const usesWeb = (pkg) => { pkg.dependencies["@rouge-kit/web"] = "*"; };

test("an app that depends on the web view names the web engine too, and no other app does", async () => {
  const framework = frameworkFile(WITH_ENGINE);
  const out = await packaged(app(usesWeb), "x86_64", framework);
  assert.ok(read(out, "metadata").includes(`autodelete=false

[Extension com.example.Platform.Web]
directory=lib/web-engine
version=1-26.08
no-autodownload=false
autodelete=false

[X-Rouge]
follows-shortcut-key=true

[Rouge Framework]
`), read(out, "metadata"));
  assert.deepEqual(readdirSync(join(out, "files/lib/web-engine")), []);
  const plain = await packaged(SAMPLE, "x86_64", framework);
  assert.doesNotMatch(read(plain, "metadata"), /Platform\.Web/);
  assert.ok(!existsSync(join(plain, "files/lib/web-engine")));
});

test("an app without a web view is packaged byte for byte as before, whether the framework names an engine or not", async () => {
  assert.deepEqual(contents(await packaged(SAMPLE, "x86_64", frameworkFile(WITH_ENGINE))), contents(PACKAGE));
});

test("the check lets the engine's empty folder through, and refuses one with anything in it", async () => {
  const framework = frameworkFile(WITH_ENGINE);
  const dir = app(usesWeb);
  const out = await packaged(dir, "x86_64", framework);
  const check = () => checkPackage({ dir, out, framework: readFramework(framework), arch: "x86_64" });
  assert.doesNotThrow(check);
  writeFileSync(join(out, "files/lib/web-engine/engine"), "x", { mode: 0o644 });
  assert.throws(check, /files\/lib\/web-engine\/engine is a file outside the layout/);
  rmSync(join(out, "files/lib/web-engine"), { recursive: true });
  assert.throws(check, /files\/lib\/web-engine is missing/);
});

test("a framework.json without a web engine refuses an app with a web view, and half of one refuses every app", async () => {
  await assert.rejects(packaged(app(usesWeb)), /names no web engine/);
  await assert.rejects(packaged(SAMPLE, "x86_64", frameworkFile({ ...SAID, web_engine: "com.example.Platform.Web" })), /"web_engine_branch" is missing/);
});

/** An app that ships in `languages` and gives these reasons, its catalogs filled by `say`. */
const recorder = (languages, permissions, say) => {
  const dir = app((pkg) => Object.assign(pkg.kit, { languages, permissions }));
  for (const language of languages.filter((l) => l !== "en")) {
    extract(dir, [language]);
    const file = join(dir, "locales", `${language}.json`);
    const catalog = JSON.parse(readFileSync(file, "utf8"));
    for (const [id, entry] of Object.entries(catalog.messages)) {
      const word = Object.keys(permissions).find((w) => reasonId(w) === id);
      // Every other text of the template is given its English: a declared language lacks none.
      Object.assign(entry, { state: "draft", translation: word ? say(word, language) : entry.source });
    }
    writeFileSync(file, JSON.stringify(catalog));
  }
  return dir;
};
/** A group of a key file, as written: each key with its value's escapes undone. */
const group = (text, name) => Object.fromEntries(text.split(`[${name}]\n`)[1].split("\n\n")[0].split("\n").map((line) => {
  const at = line.indexOf("=");
  return [line.slice(0, at), line.slice(at + 1).replace(/\\(s|\\)/g, (_, c) => (c === "s" ? " " : "\\"))];
}));

test("a permission's reason is in the package's metadata, in every language the app ships (D450, T2304)", async () => {
  // The eight that the framework has its own words in.
  const languages = ["en", "de", "es", "fr", "it", "ko", "pt-BR", "zh-Hans"];
  const permissions = { location: { reason: "To show where {you} are" }, microphone: { reason: " To record a \\ voice; a=b" }, camera: { reason: "a".repeat(120) } };
  const said = (word, language) => (word === "microphone" && language === "de" ? " Für Sprachnachrichten: \\\\ und \\{so\\}" : word === "camera" && language === "ko" ? "가".repeat(120) : word === "camera" && language === "de" ? "😀".repeat(120) : `${word} in ${language}`);
  const dir = recorder(languages, permissions, said);
  const out = await packaged(dir);
  const metadata = read(out, "metadata");
  const keys = ["", "[de]", "[es]", "[fr]", "[it]", "[ko]", "[pt_BR]", "[zh_CN]"];
  // The words in one order whatever the declaration's, English first, then the languages by key.
  assert.deepEqual(Object.keys(group(metadata, "X-Sandbox-Permissions")), ["microphone", "camera", "location"].flatMap((w) => keys.map((k) => w + k)));
  const values = group(metadata, "X-Sandbox-Permissions");
  assert.equal(values.microphone, " To record a \\ voice; a=b");
  assert.equal(values["microphone[de]"], " Für Sprachnachrichten: \\ und {so}");
  assert.equal(values["microphone[pt_BR]"], "microphone in pt-BR");
  assert.equal(values["microphone[zh_CN]"], "microphone in zh-Hans");
  assert.equal(values.camera, "a".repeat(120));
  assert.equal(values["camera[de]"], "😀".repeat(120));
  assert.equal(values["camera[ko]"], "가".repeat(120));
  assert.equal(values.location, "To show where {you} are");
  // As the key file holds them: a space at the start as \s, a backslash twice.
  assert.match(metadata, /^microphone=\\sTo record a \\\\ voice; a=b$/m);
  assert.match(metadata, /^microphone\[de\]=\\sFür Sprachnachrichten: \\\\ und \{so\}$/m);
  // Nothing of Flatpak's own is added: a reason grants nothing (D184).
  assert.match(metadata, /\[Context\]\nsockets=wayland;\ndevices=dri;\n\n/);
  assert.match(metadata, /\n\n\[X-Sandbox-Permissions\]\n[^[]*(\[[a-z]+(_[A-Z]+)?\]=.*\n[^[]*)*\n\[Rouge Framework\]\n/);

  // The check reads the section back against the declaration and the catalogs carried.
  const check = () => checkPackage({ dir, out, framework: SAID, arch: "x86_64" });
  check();
  writeFileSync(join(out, "metadata"), metadata.replace("microphone[fr]=", "microphone[fr]=x"));
  assert.throws(check, /metadata is not what the declaration gives/);
  writeFileSync(join(out, "metadata"), metadata);
  rmSync(join(out, "files/lib/app/dist/app.locales/it.json"));
  assert.throws(check, /the reason for camera is missing in it/);
});

test("a reason that a shipped language lacks, or says too long or in two lines, stops the packaging", async () => {
  const permissions = { microphone: { reason: "To record voice messages" } };
  for (const [translation, why] of [
    ["", /de {2}missing {2}kit\.permissions\.microphone\.reason/],
    ["a".repeat(121), /de {2}reason {2}kit\.permissions\.microphone\.reason .*it is 121 characters, over 120/],
    ["Zum\nAufnehmen", /de {2}reason .*line break/],
    ["Zum \u202EAufnehmen", /de {2}reason .*direction/],
    ["Zum {|x|} Aufnehmen", /de {2}reason .*text alone/],
  ]) {
    const dir = recorder(["de"], permissions, () => translation);
    const out = fresh("out");
    await assert.rejects(packageApp({ dir, out, framework: FRAMEWORK, arch: "x86_64" }), why, JSON.stringify(translation));
    assert.equal(existsSync(out), false);
  }
  // A changed English leaves the translation as stale, under the same id.
  const dir = recorder(["de"], permissions, () => "Zum Aufnehmen");
  const file = join(dir, "package.json");
  writeFileSync(file, readFileSync(file, "utf8").replace("To record voice messages", "To call your friends"));
  await assert.rejects(packaged(dir), /de {2}stale {2}kit\.permissions\.microphone\.reason/);
  // Without permissions, no group.
  assert.equal(read(PACKAGE, "metadata").includes("X-Sandbox-Permissions"), false);
});

// The files that make a built app of ours a Flatpak on the shared framework,
// written from the app's own declaration (the `kit` section of its
// package.json; os/docs/app-delivery.md). A stand-in until the framework's
// own packaging command writes them.
//
//   node app-files.mjs APPDIR OUT FRAMEWORK_JSON ARCH
//
// OUT gets the layout `flatpak build-export` takes:
//   metadata                      the app's id, platform, permissions and its use of the framework
//   files/lib/app/                package.json and dist/app.mjs, as they are
//   files/bin/start               runs the framework's kit-run on them
//   export/share/applications/    the desktop entry
//   branch                        the app's branch
//
// Permissions: what the framework itself needs, a window (Wayland) and the
// graphics card, both within the image's ceiling (os/docs/flatpak-ceiling.md).
// The declaration has no field for more yet (D204); when it has one, it is
// read here.
import { chmodSync, cpSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [appDir, out, frameworkJson, arch] = process.argv.slice(2);
if (!arch) throw new Error("usage: app-files.mjs APPDIR OUT FRAMEWORK_JSON ARCH");
const { extension, branch, platform, directory, libraries, start, app_branch } = JSON.parse(readFileSync(frameworkJson, "utf8"));
for (const v of [extension, branch, platform, directory, libraries, start, app_branch])
  if (typeof v !== "string" || !/^[A-Za-z0-9._/-]+$/.test(v)) throw new Error(`${frameworkJson}: ${v}`);

const { kit } = JSON.parse(readFileSync(join(appDir, "package.json"), "utf8"));
if (!/^com\.rougeos(\.[A-Za-z][A-Za-z0-9]*)+$/.test(kit?.id ?? "")) throw new Error(`${appDir}: kit.id is not com.rougeos.*: ${kit?.id}`);
if (typeof kit.name !== "string" || /[\n\r]/.test(kit.name) || !kit.name) throw new Error(`${appDir}: kit.name is not one line`);
if (kit.hasWindow !== true) throw new Error(`${appDir}: an app with no window is not delivered this way`);

const put = (path, text) => {
  mkdirSync(join(out, path, ".."), { recursive: true });
  writeFileSync(join(out, path), text);
};
put("metadata", `[Application]
name=${kit.id}
runtime=org.freedesktop.Platform/${arch}/${platform}
sdk=org.freedesktop.Sdk/${arch}/${platform}
command=start

[Context]
sockets=wayland;
devices=dri;

[Extension ${extension}]
directory=${directory}
version=${branch}
add-ld-path=${libraries}
no-autodownload=false
autodelete=false
`);
put("branch", `${app_branch}\n`);
put("files/bin/start", `#!/bin/sh
exec /app/${directory}/${start} /app/lib/app "$@"
`);
chmodSync(join(out, "files/bin/start"), 0o755);
// Where the framework is mounted: Flatpak needs the folder in the app.
mkdirSync(join(out, "files", directory), { recursive: true });
put(`export/share/applications/${kit.id}.desktop`, `[Desktop Entry]
Type=Application
Name=${kit.name}
Exec=start
`);
mkdirSync(join(out, "files/lib/app/dist"), { recursive: true });
cpSync(join(appDir, "package.json"), join(out, "files/lib/app/package.json"));
cpSync(join(appDir, "dist/app.mjs"), join(out, "files/lib/app/dist/app.mjs"));
console.log(`${kit.id} "${kit.name}" on ${extension} ${branch} and the Platform ${platform}`);

# The image's list of our own system apps (D85's refinement; D225, point 2;
# spec 32, section 3.1; T519): the apps of the image that may run with no
# window and no status icon, left out of the list of what runs in the
# background. Files alone today.
#
#   /usr/lib/rouge/system-apps.list   one app id a line (os/files/apps/system-apps.list)
#
# Read by the session's background service (spec 32, section 3.1), which is
# not built yet: until it is, nothing reads this file, and it is shipped in
# the form the proposal gives (kit/docs/proposals/app-lifetime.md, section 8,
# "The base system", item 2), the ids written by the build. An id is checked
# against the apps of the image before it goes in: each must be an app under
# /usr/lib/rouge/apps that declares kit.runsWithoutWindow, with its unit in
# /usr/lib/systemd/user. So an app is added here and its element in
# build-depends together.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/apps/system-apps.list
  directory: os-apps

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- rouge/nodejs.bst
- apps/files.bst

variables:
  appsdir: '%{prefix}/lib/rouge/apps'
  userunits: '%{prefix}/lib/systemd/user'

config:
  build-commands:
  - |
    node -e '
      const fs = require("fs");
      const apps = "%{appsdir}", units = "%{userunits}";
      const ids = fs.readFileSync("os-apps/system-apps.list", "utf8").split("\n")
        .map(l => l.replace(/#.*/, "").trim()).filter(Boolean);
      const declared = {};
      for (const n of fs.readdirSync(apps)) {
        const p = `${apps}/${n}/package.json`;
        if (!fs.existsSync(p)) continue;
        const kit = JSON.parse(fs.readFileSync(p, "utf8")).kit || {};
        if (kit.id) declared[kit.id] = { n, kit };
      }
      const bad = [];
      if (ids.length === 0) bad.push("the list names no app");
      if (new Set(ids).size !== ids.length) bad.push("an id is named twice");
      for (const id of ids) {
        const a = declared[id];
        if (!a) { bad.push(`${id}: no app under ${apps} declares it`); continue; }
        if (a.kit.runsWithoutWindow !== true) bad.push(`${id} (${apps}/${a.n}): kit.runsWithoutWindow is not true`);
        if (!fs.existsSync(`${units}/app-${id}.service`)) bad.push(`${id}: no ${units}/app-${id}.service`);
        console.log(`${id}: ${apps}/${a.n}, runs without a window, unit app-${id}.service`);
      }
      if (bad.length) { console.error("system-apps.list:\n  " + bad.join("\n  ")); process.exit(1); }'

  install-commands:
  - install -Dm644 os-apps/system-apps.list "%{install-root}%{prefix}/lib/rouge/system-apps.list"

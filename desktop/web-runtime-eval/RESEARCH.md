# Research notes: one shared web engine as the app runtime

Desk research behind [README.md](README.md), sections "Precedents" to "The middle path". Read
from public sources on 2026-12-15; nothing here was measured unless it says so. "Reading" marks our
own interpretation; everything else has a source. Several sources are bug trackers, forums and
press, and are weaker than vendor documentation; they are marked where it matters.

## 1. Precedents

| Who | Architecture | Engine shared across apps? | Outcome | Numbers that exist |
| --- | --- | --- | --- | --- |
| LG webOS TV and webOS OSE (Web App Manager) | One WAM daemon holds the Chromium browser side for every web app; renderers per app, which can be shared; LS2 bus to system services; Enact (React) | Yes: one browser side; renderer per app | Ships on LG TVs since 2014 | LG claimed 60 % faster boot and about 70 % faster app launch for webOS 2.0 (marketing); one developer reports 23–24 s launches on webOS 4 and 10–12 s on 6 and 7 |
| Palm webOS (2009–2011) | LunaSysMgr: WebKit plus a card window manager; Mojo apps in one WebKit instance (the one-process detail is inferred) | Yes, probably one process | Abandoned 2011; LG bought it | 256 MB phones "regularly exhaust[ed]" memory; poor frame rates (press post-mortem) |
| ChromeOS | Native shell (Ash, C++ Views); System Web Apps (Files, Settings) and installed web apps in the one Chrome browser process, renderers per site | Yes: one browser process | Chrome Apps retired (about 1 % of desktop users); System Web Apps and PWAs continue; Lacros (browser split from the OS) cancelled in 2024 | Out-of-memory design assumed 1–2 GB and no swap; tab and app discarding |
| Firefox OS, then KaiOS | One b2g process with Gecko and the web-based system app (the shell was web); each app its own process forked from a pre-initialised one (Nuwa) | Engine image shared copy-on-write; process per app | Firefox OS ended 2015–2016; KaiOS continues on feature phones, with engine jumps that broke apps | 128 MB phones with about 60–70 MB for Gecko; app processes about 4–6 MB USS each; 1 s cold-launch target, Settings 2.95 s |
| Tizen (Samsung TVs, watches) | Launchpad preloads the engine and forks per app; a UI and a web process per app | Code shared; process per app | TVs continue; watches moved to Wear OS in 2021 | TV certification: launch within 10 s, 5 s ideal; background apps killed under pressure |
| WebView2 Evergreen (Windows) | One runtime for every app, updated with Edge, binaries hard-linked with Edge; a browser process group per user-data folder, so in practice per app | Binaries yes; processes no | Succeeds; new Teams moved to it in 2023 | Teams' "50 % less memory" bundles a framework rewrite with the runtime change; a fixed-version runtime is over 250 MB per app |
| Android System WebView | Provider updated from the store since Android 5; one sandboxed renderer per app since Android 8 | Code shared; processes per app | Succeeds | Low-memory devices kept an in-process renderer |
| Tauri | The system web view (WebKitGTK, WKWebView, WebView2) | Engine code shared with the OS | Growing | Against Electron: lighter on macOS, heavier on Linux (vscode.dev 572 MB against 222 MB in one informal test); WebKitGTK version and rendering complaints on Linux |
| Shared Electron runtime | Proposed in 2014 (electron#673, still open); proofs of concept; Google's Carlo drove installed Chrome from Node | Proposed only | Never shipped; Carlo unmaintained since 2020 | Stalled on version compatibility and on who would maintain it |
| Sailfish OS, Ubuntu Touch | Native Qt/QML apps; Gecko (Sailfish) or Oxide, a Chromium wrapper (Ubuntu) for web content | Engine for web content only | Sailfish's engine lags (ESR 91); Oxide abandoned as unmaintained with known security holes | – |
| Steam client | The whole client UI on CEF since 2023, shared with Steam Deck | One app, one engine | Kept | Forum reports: about 400 MB before, 700 MB idle after |
| Windows 8 HTML apps | One WWAHost process per app, engine shared with IE, WinRT projected into JavaScript | Code shared; process per app | Faded; WinJS frozen | – |

What recurs (reading of the table):

- **Every system that lasted shares the engine's code and its browser-side services, not one
  process for every app's content.** Each app has at least its own renderer process. The ones that
  ran all apps in one engine instance (Palm) ran out of memory and frame rate on the hardware of
  their day.
- **The OS owns app lifecycle and kills web apps freely under memory pressure** (ChromeOS
  discarding, Firefox OS kill thresholds, TV "app will restart to use memory efficiently").
- **The shell is almost never web.** ChromeOS's shell is native; webOS's is Qt/QML; Windows is
  moving web and React parts of its shell back to native for latency (press, 2026). Firefox OS and
  Palm, where the shell was web, both failed, for mostly commercial reasons.
- **Version skew is the standing cost of an evergreen shared engine.** Microsoft added a per-app
  downgrade policy to WebView2 in 2026 and tells developers to test against Canary.
- **Small owners of an engine fork do not keep up** (Oxide, Sailfish, Palm's staffing).

Sources: webOS: webosose.org/docs/guides/core-topics, webosose.org/blog/2019/11/22/wam-in-webos-ose,
github.com/webosose/wam, lg.com newsroom (CES 2015), forum.webostv.developer.lge.com (launch time
thread), slideshare "WAM: an embedded web runtime history" (Igalia, 2023). Palm: lwn.net/Articles/471924,
O'Reilly "Palm webOS" ch. 1.5, The Verge "Pre to postmortem" (2012), NYT 2012-01-02. ChromeOS:
chromium.googlesource.com/chromium/src/+/HEAD/chrome/browser/ash/system_web_apps/README.md,
blog.chromium.org/2016/08/from-chrome-apps-to-web.html, 9to5google.com/2024/07/12/chromeos-lacros-ending,
chromium.org/chromium-os/chromiumos-design-docs/out-of-memory-handling. Firefox OS:
blog.mozilla.org/nnethercote/2014/02/11/nuwa-has-landed, wiki.mozilla.org/FirefoxOS/Tarako,
hacks.mozilla.org/2014/09/low-price-smartphones-memory-management-and-optimization-on-firefox-os,
bugzilla.mozilla.org 957509, 948648; engadget.com/2015/12/08/mozilla-halts-firefox-os-phone-efforts;
developer.kaiostech.com/docs/sfp-4.0. Tizen: download.tizen.org conference slides (2013, 2014),
developer.samsung.com (launch-time optimisation, signage checklist, memory guide). WebView2:
learn.microsoft.com/microsoft-edge/webview2/concepts/process-model, .../evergreen-vs-fixed-version,
.../distribution, .../how-to/prerelease-testing; microsoft.com/microsoft-365/blog/2023/03/27;
techcommunity.microsoft.com (Teams architecture post). Android: chromium.googlesource.com
android_webview/docs/webview-providers.md and android_webview/renderer. Tauri: github.com/tauri-apps/tauri/issues/5889,
github.com/tauri-apps/wry/discussions/1014, v2.tauri.app/develop/debug/linux-graphics. Electron runtime:
github.com/electron/electron/issues/673, github.com/GoogleChromeLabs/carlo/issues/163. Sailfish and Ubuntu:
sailfishos.org/develop/docs/sailfish-components-webview, fosdem.org 2025 talk 6411, forums.ubports.com/post/41571.
Steam: developer.valvesoftware.com/wiki/Chromium_Embedded_Framework, steamcommunity.com forum threads.
Windows: learn.microsoft.com/previous-versions/windows/apps/hh781223, github.com/winjs/winjs,
windowslatest.com 2026-03-21 (press).

## 2. What the web platform gives, against the requirements

| Requirement | What Chromium gives | Limits found |
| --- | --- | --- |
| Text, bidi, complex scripts, emoji (D42) | HarfBuzz shaping, ICU bidi, fontconfig fallback; the most mature text stack there is (reading) | Fallback depends on the fonts shipped |
| Input methods | Wayland text-input-v3 the default since April 2025 (chromium commit e48954bd) | Results vary by compositor and input method; regressions reported in 2026. Our compositor would have to implement text-input-v3 well, as it must anyway |
| Accessibility on Linux | One cross-platform tree mapped to ATK/AT-SPI; GLib and ATK needed, not GTK | Chromium's own page still calls Linux desktop accessibility "not really supported"; Orca needs a flag and has known gaps (chromium.org/developers/accessibility/linux-accessibility, wiki.gnome.org/Projects/Orca/Chromium). Linux is its weakest platform |
| Accessibility on macOS and Windows (D50, D56) | Mature NSAccessibility and UIA mappings used daily by VoiceOver, NVDA and JAWS | As good as the app's semantic HTML and ARIA; a component library must build roles, focus and keys in |
| Native text controls on macOS (D53) | Web text fields are not AppKit controls; Chromium implements the text-input client itself | D53 as written is not met by any web engine (reading) |
| Animation off the main thread (D51) | Transform, opacity and filter animations on the compositor thread; scroll-driven animations; View Transitions (same-document everywhere, cross-document in Chrome and Safari); `linear()` for spring-shaped easing | Velocity-aware, interruptible springs and gesture physics need JavaScript on the main thread; anything touching layout does too. Measured here: the demo's spring, layout (FLIP), enter and exit, shared-element and scroll-linked effects all work |
| Blur and effects without a GPU (D40) | Software compositing works; `backdrop-filter` is drawn by Skia on the CPU | Backdrop filters are the most expensive compositor effect; WebGL's software fallback (SwiftShader) is being removed, so without a GPU WebGL and WebGPU are effectively gone |
| An interface for agents (D51) | DevTools protocol: full accessibility tree (`Accessibility.getFullAXTree`), DOM, input, screenshots, tracing; WebDriver BiDi; Playwright and Puppeteer; agent tools already built on it | The strongest point of the web route: every app is inspectable and drivable with no work by its developer. Exposing it safely per app is our work (the protocol gives full control of the page) |
| Hot reload and tooling | Vite HMR, React Fast Refresh, DevTools | None |
| npm ecosystem | All of it, for the UI | Node APIs are not in the page (see section 4 of the README) |
| Media | WebRTC, open codecs; H.264 and AAC need proprietary-codec builds (patents) | Hardware decode on Linux is fragile (VA-API); software decode in the cloud |
| WebGPU | Linux rollout from Chrome 144 (Intel Gen12+), NVIDIA on Wayland from 147–148 | Not on all Linux GPUs; never without a GPU |
| PDF, printing | PDFium viewer; CUPS printing with Chrome's own print preview | The system print dialog needs GTK or Qt; CUPS temporary queues not supported |
| Drag and drop, clipboard | Wayland data device, primary selection, async Clipboard API | Reports of drops from file managers failing under native Wayland |
| Several windows, popups and menus that leave the window | `window.open`, Window Management API, Document Picture-in-Picture; `<select>` and context menus as Wayland popups | Popover and dialog stay inside the window; an app cannot place its own menu, tooltip or panel outside it without the embedder |
| System integration | File chooser through the desktop portal; notifications over D-Bus | A plain web app gets no tray icon and no global shortcuts; Electron adds them. In a shared engine, every such API is ours to add as a privileged bridge |
| Start-up and memory (D42, D48) | Site isolation costs about 10–13 % on desktop (Chrome 67 figure) | Measured in the README: this is where the web route loses most |

Sources: chromium.googlesource.com commit e48954bdc391fcba2fd20a5a40a8a16332cf1638; fcitx-im.org/wiki/Using_Fcitx_5_on_Wayland;
developer.chrome.com/blog/hardware-accelerated-animations; developer.chrome.com/docs/css-ui/scroll-driven-animations;
developer.chrome.com/docs/web-platform/view-transitions; developer.chrome.com/docs/css-ui/css-linear-easing-function;
chromium.org/developers/design-documents/image-filters; chromium.googlesource.com/.../docs/gpu/swiftshader.md;
groups.google.com/a/chromium.org/g/blink-dev/c/yhFguWS_3pM; developer.chrome.com/blog/full-accessibility-tree;
pptr.dev/webdriver-bidi; developer.chrome.com/blog/new-in-webgpu-144 and -147-148; chromium.googlesource.com/.../docs/gpu/vaapi.md;
chromium.org/developers/design-documents/print-preview; bugs.kde.org/show_bug.cgi?id=484018;
developer.chrome.com/docs/capabilities/web-apis/window-management; .../document-picture-in-picture;
chromium source ui/shell_dialogs/select_file_dialog_linux_portal.cc and chrome/browser/notifications/notification_platform_bridge_linux.cc;
electronjs.org/docs/latest/api/tray and global-shortcut; chromium.org/Home/chromium-security/site-isolation.

## 3. Lighter engines

- **WPE WebKit** (no GTK): since 2.54 its own platform layer is the default, with Wayland, DRM and
  headless back ends, and it hands finished frames to an embedder as buffers (DMA-BUF or shared
  memory), which a compositor of ours could place itself (wpewebkit.org/about/architecture.html).
  One shared network process and a web process per view, as in WebKitGTK (reading; confirmed for
  WebKitGTK 6). AT-SPI over D-Bus since 2.36; accessibility on the new platform layer was in
  progress in 2025 and its shipped state was not confirmed. No official memory figures; embedded
  targets are 512 MB to 1 GB devices. Not packaged in Fedora; not measured here.
- **WebKitGTK 6** (measured here as a data point; it needs GTK, so it is out under D54): Skia
  since 2.46; Tauri on Linux reports blank windows on some GPUs, slow canvas paths and version
  spread across distributions (v2.tauri.app/develop/debug/linux-graphics).
- **Servo:** a `WebView`-based embedding API in Rust with tagged releases since October 2025;
  accessibility through AccessKit is experimental and one-way (no actions yet); Tauri's Servo
  runtime (Verso) was discontinued. Coverage of a full React app was not measured (reading: still
  behind Blink and WebKit). servo.org blog 2025–2026; book.servo.org/design-documentation/accessibility.
- **Ladybird** reached its first alpha in November 2026, with no embedding API. **Ultralight** is
  proprietary.

## 4. What it would cost to ship the engine

- **Nobody builds Chromium with BuildStream** that we found; GNOME's BuildStream project builds
  WebKitGTK; freedesktop-sdk has no Chromium or Qt element (gitlab.gnome.org/GNOME/gnome-build-meta).
  Flathub's Chromium builds on the freedesktop SDK from a third-party source tarball (981 MB xz for
  159), with Chromium's own prebuilt clang, Rust and Go pulled in as sources, and 13 patches
  (github.com/flathub/org.chromium.Chromium). Debian carries 147 patches and builds with the system
  clang. Upstream supports only its bundled toolchain.
- **Build cost:** upstream asks for at least 100 GB of disk and 16 GB or more of RAM. On GitHub's
  standard 4-CPU runner a full build took about 8.5 to 10 hours in a public project
  (ungoogled-chromium-portablelinux), which fits the 6-hour job limit only by stopping ninja at
  5 hours and carrying the build tree to the next job as an artifact; another project (Helium)
  builds x86_64 in 26 minutes and arm64 in 55 minutes on 64-CPU runners. Estimate: a BuildStream
  element cannot be split across jobs that way, so it needs large runners or remote execution.
- **Reproducible:** yes by others. Debian reproduces Chromium bit for bit on amd64 (its arm64
  tests fail to build it) and Arch reproduces 159 (tests.reproducible-builds.org,
  reproducible.archlinux.org). Chromium's own deterministic-build bots check it.
- **Cadence:** a new major every two weeks since Chrome 153 (September 2026), weekly security
  updates, 100 to 270 security fixes per major (159: 273, 6 critical); Extended Stable every eight
  weeks (developer.chrome.com/blog/chrome-two-week-release). Estimate: with two architectures, four
  to eight engine builds a month, and someone permanently on it; distributions with more people
  than us lag by weeks (Debian unstable was at 156 when 159 shipped).
- **Size:** Chrome 159's package installs 456 MB; Fedora's Chromium folder here is 361 MB; Electron
  45's runtime folder 279 MB; CEF about 354 MB installed (measured or from package indexes).
- **GTK:** optional at run time. Without it the file chooser goes through the portal (the default
  already), input methods through text-input-v3, accessibility needs GLib and ATK but not GTK; the
  system print dialog is lost; window decorations and theming fall back to Chromium's own
  (read from Chromium source; decorations not checked).
- **Sandbox in Flatpak:** Flatpak blocks the namespaces Chromium's sandbox needs; Flathub's
  Chromium patches it to spawn its processes through Flatpak's sandbox, and Electron apps use zypak
  (an LD_PRELOAD shim). Seccomp stays; the zygote's own namespaces are lost (github.com/refi64/zypak;
  security-dev discussion 2019). If the engine is part of the OS and apps are Flatpaks, the engine is
  outside the app sandboxes, and our own sandboxing of each renderer replaces Flatpak's role for the
  UI (reading).
- **Licences:** BSD-3 for Chromium itself; FFmpeg LGPL-2.1; NSS MPL; H.264 and AAC need patent
  handling (Flathub ships them as a separate extension; Fedora uses ffmpeg-free).

## 5. Security and robustness of one shared engine

- **What isolates apps:** with site isolation (on by default on desktop), each renderer is locked to
  one site; documents in different storage partitions never share a renderer; the browser process
  checks every renderer request (chromium docs/process_model_and_site_isolation.md). Apps on
  different origins, or each in its own partition, are as isolated from each other as two websites.
- **What an app can be granted:** only what the embedder exposes. Chrome's own models are Isolated
  Web Apps (signed bundles with a strict policy that unlock raw sockets and embedded frames; still
  only on managed ChromeOS and behind a flag on desktop) and ChromeOS's System Web Apps, which get
  Mojo interfaces after security review (developer.chrome.com/docs/iwa/introduction,
  chromium docs/chrome_untrusted.md). Every system API an app needs (files, notifications, tray,
  shortcuts, SQLite, processes) is a bridge we would design, review and keep.
- **What a crash takes down:** a renderer crash takes one app (or the apps sharing it); a GPU process
  crash is recovered, with fallbacks after repeated crashes; the network service restarts in a new
  process; **a browser process crash takes every app down at once** (reading from the architecture;
  the docs cover the first three: content/browser/gpu/fallback.md, services/network/README.md).
- **Memory pressure:** desktop Linux Chromium has no system memory-pressure signal of its own
  (components/memory_pressure, read from source); the OS would have to tell it, and decide which
  apps to discard.
- **Updates and skew:** a running app keeps the old engine until it is restarted (WebView2's model);
  every app moves to the new engine at the next start, whether it was tested on it or not. Microsoft
  added a per-app N-1 or N-2 downgrade policy in 2026 after enterprise breakage reports.

## 6. The desktop shell as web content

- ChromeOS's shell is native Views; webOS's is a Qt/QML Wayland compositor with web apps beside it;
  Firefox OS's was web (the system app ran the window manager in JavaScript); Windows 11's Start menu
  parts in React Native are being moved to WinUI for latency (press); Steam's whole client is CEF.
- No Chromium, Electron or WPE build speaks the layer-shell protocol that panels and docks use. A web
  shell needs an embedder that owns the surfaces: either the compositor places the engine's buffers
  as its own layers (WPE's platform layer is the cleanest fit), or a separate client draws the
  engine's frames onto layer-shell surfaces.
- At login, a web shell means the engine's fixed cost (measured: 190 to 290 MB with no app, 380 MB for Chromium as shipped)
  is paid before the first app, plus one renderer for the shell.

## 7. The middle path

- **Our React interface on the DOM.** This evaluation's demo is, in effect, that port done by hand:
  the basics, task list and shared components moved over with element and prop renames (`view` to
  `div`, `text` to `span`, `onPress` to `onClick`, `testID` to `data-testid`, `onChangeText` to
  `onChange`) and kept their line counts (Basics 71 to 70 lines, Tasks 88 to 82, ui 54 to 53);
  Tailwind classes work as they are, since our vocabulary is a subset of Tailwind's. What needed
  work: our own motion utilities (springs, enter and exit, loops) as 50 lines of CSS; the virtual
  list (15 lines more); and the motion screen (122 to 161 lines), where `layout`, `matched`, `drag`
  and `bind` became a FLIP hook, View Transitions, pointer handlers and a scroll-driven animation.
  A DOM backend for our interface is a thin React DOM component layer plus a stylesheet, in the
  manner of react-strict-dom or Tamagui (reading); the behaviour that lives in our core (focus
  scopes, popups, text editing, virtual lists, accessibility ids) would need a DOM implementation
  each, and conformance tests would have to run against both.
- What does not carry across: CSS layout is richer than ours (grid, the cascade), so DOM-only code
  would creep in unless the DOM backend accepts only our vocabulary; text selection, focus order and
  scrolling physics differ; React Native's experience (Yoga against CSS flexbox) shows the layout
  differences are the long tail (reactnative.dev/docs/strict-layout).
- **The reverse, a web view inside a native app,** is how Expo's `"use dom"` components and React
  Native's WebView work: one component runs in a web view with its own JavaScript context. For us it
  needs an engine that hands frames to an embedder (WPE's buffers, CEF's off-screen rendering, Servo's
  frame callback) and a Rune element that shows them, or a Wayland subsurface placed by the
  compositor. Not built or measured here.

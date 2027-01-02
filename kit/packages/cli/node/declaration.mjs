// An app's declaration: the `kit` section of its package.json (docs/shell-surfaces.md, "The
// app's id"). Read by `kit-react start`, `dev` and `build`.
//
//   "kit": { "id": "com.rougeos.Dock", "name": "Dock", "hasWindow": false }
//   "kit": { "id": "com.rougeos.Tasks", "name": "Tasks", "minSize": [640, 420] }
//
// - `id`: reverse-DNS, checked against Flatpak's rules for an application id. It is what the
//   display server knows the app's windows by, and the first part of its shell surfaces' names; dev mode appends `.Devel`.
// - `name`: the app's name as people read it; the window's title unless KIT_TITLE says otherwise.
// - `hasWindow`: false for a piece of the desktop that draws shell surfaces instead of a window.
// - `usesNetwork`: true for an app that uses the network: `kit-react package` then asks the sandbox for
//   it (`shared=network`). Nobody is asked (D190), so it is not one of `permissions`. Without it the
//   packaged app has no network. An app in the image runs outside any sandbox: nothing is written
//   from it. Default false.
// - `hasSurfaces`: with `hasWindow: false`, false for a piece that draws nothing on screen at all
//   (the desktop's painter, docs/painter.md): the launcher then runs its script with no drawing
//   loop, so that the connection the shell hands it stays the script's own.
// - `readsShellFeed`: with `hasWindow: false`, true for a piece that reads the compositor's feed
//   to the shell's pieces (the focused window, docs/shell-surfaces.md, "The compositor's feed");
//   `kit-react shell-piece` then writes `feed = yes` in its piece file, and the compositor hands
//   it the feed. Default false: the development strip, the background and the painter never have it.
// - `endsWhenHung`: with `hasWindow: false`, true for a piece that ends itself when one of its
//   threads stops answering, so that the compositor starts it again (T2211; docs/proposals/
//   desktop-program.md, "A program that does not answer"). The desktop's one program.
// - `takesSystemKeys`: with `readsShellFeed`, true for the one piece that is told on its feed of
//   the system keys (volume, the lights, the media keys) and of Caps Lock, which no app then gets
//   (T555; docs/shell-surfaces.md, "The compositor's feed"): `kit-react shell-piece` writes
//   `keys = system`. Only the menu bar.
// - `locksScreen`: with `readsShellFeed`, true for the one piece whose menu locks the screen
//   (T1516; docs/shell-surfaces.md, "The compositor's feed"): `kit-react shell-piece` writes
//   `may_lock = yes`. Only the menu bar.
// - `ordersSessionEnd`: with `readsShellFeed`, true for the one piece that asks the other windows
//   to close before a sign-out, a restart or a shutdown (T933; docs/shell-surfaces.md, "The
//   compositor's feed"): `kit-react shell-piece` writes `ends = yes`. Only the menu bar.
// - `drawsLock`: with `hasWindow: false`, true for the one piece that draws the locked screen
//   (T2218; docs/shell-surfaces.md, "The locked screen"): `kit-react shell-piece` writes
//   `lock = yes`, and the compositor hands it a line of its own. It has no feed.
// - `drawsPersonalSetup`: with `hasWindow: false`, true for the one piece that draws personal setup
//   (T2946; docs/shell-surfaces.md, "Personal setup's line"): `kit-react shell-piece` writes
//   `personal_setup = yes`, and the compositor hands it a line of its own (T2964). It has no feed.
// - `readsAppStates`: with `readsShellFeed`, true for the one piece that is told on its feed how each
//   app is (its windows, whether it answers, whether it is opening) and may have the compositor end a
//   program that is no app (T662; docs/shell-surfaces.md, "How each app is"): `kit-react shell-piece`
//   writes `apps = yes`. Only the desktop's program.
// - `showsAppMenus`: with `readsShellFeed`, true for the one piece that is told on its feed whose window is in
//   front and where its menus are, and that may have the person's press run an item of them there (T741;
//   docs/proposals/app-commands-on-the-desktop.md): `kit-react shell-piece` writes `app_menus = yes`. Only the
//   desktop's program.
// - `launcherSurface`: with `readsShellFeed`, the name of the piece's shell surface that is the
//   launcher's panel, which the compositor itself shows at the launcher's key (T972;
//   docs/shell-surfaces.md, "The launcher's panel"): `kit-react shell-piece` writes
//   `launcher = <id>.<name>`. One piece only.
// - `switcherSurface`: with `readsShellFeed`, the name of the piece's shell surface that shows the
//   apps while one is chosen with Command-Tab (the compositor keeps it off the screen until then).
// - `wordsSurface`: with `readsShellFeed`, the name of the piece's shell surface that shows the words of a
//   typing method (T1922; docs/shell-surfaces.md, "The list of words"): `kit-react shell-piece` writes
//   `words = <id>.<name>`. One piece only: it is told what the person is typing.
// - `dockSurface`: with `readsShellFeed`, the name of the piece's shell surface that shows the person's
//   windows (T2390; docs/shell-surfaces.md, "The dock's windows"): `kit-react shell-piece` writes
//   `dock = <id>.<name>`. One piece only.
// - `areaSurface`: with `readsShellFeed`, the name of the piece's shell surface that the compositor
//   shows beside the desktop's end edge as it moves that edge in (T1731; docs/shell-surfaces.md):
//   `kit-react shell-piece` writes `area = <id>.<name>`. One piece only.
// - `reservingSurfaces`: with `hasWindow: false`, the names of the piece's shell surfaces that keep
//   space from windows (`isSpaceReserved`), `["menu-bar", "dock"]`: `kit-react shell-piece` writes
//   `reserves = yes` and `zones = <id>.<name> <id>.<name>`, and the session's start waits for the
//   space of every one (T780). A surface that does not always reserve is not named.
// - `questionSurface`: with `readsShellFeed`, the name of the piece's shell surface that puts the
//   system's questions about what an app may do to the person (T1734).
// - `memorySurface`: with `readsShellFeed`, the name of the piece's shell surface that asks what to end
//   when memory runs out (T2487; desktop/compositor/docs/memory-line.md): `kit-react shell-piece` writes
//   `memory = <id>.<name>`. One piece only.
// - `bannerSurface`: with `readsShellFeed`, the name of the piece's shell surface that shows
//   notifications as they come (T2431; docs/shell-surfaces.md, "The key to what waits"):
//   `kit-react shell-piece` writes `banners = <id>.<name>`. One piece only.
// - `restoresApps`: with `readsShellFeed`, true for the one piece that starts the apps of the last
//   session again (T426; docs/proposals/restoring-apps.md): `kit-react shell-piece` writes
//   `restores = yes`. One piece only.
// - `showsAwakeApps`: with `readsShellFeed`, true for the one piece that shows which apps keep the
//   screen on and stops one (T868; desktop/compositor/README.md, "Keeping the screen on"):
//   `kit-react shell-piece` writes `awake = yes`. One piece only; while none says it, no app can
//   keep the screen on.
// - `minSize`: `[width, height]` in points, the smallest the app's window may be made; none: kit's
//   default (420 by 400), lowered to the window's size. Only for an app with a window.
// - `size`: `[width, height]` in points, the window's first size, at least `minSize` on each side;
//   none: kit's (1000 by 760). Not a fixed size: the person resizes the window, and an app that
//   keeps its window's last size in its database restores it over this (D501). `--size` overrides
//   it, for development. Only for an app with a window.
// - `titleBar`: "shown" (the default) or "hidden": the window without the platform's title bar,
//   the app drawing its own bar there (docs/protocol.md, "The window's title bar").
//   `--title-bar` overrides it. Only for an app with a window.
// - `runsWithoutWindow`: true for an app whose process stays when the person closes its window,
//   with its state, and that opens and closes its window itself (`<Window>`,
//   docs/app-structure.md, "An app that runs without a window"; T486). Only for an app with a
//   window; its JavaScript runs in a worker (the default). Default false: the window's close ends
//   the process.
// - `actions`: what a launch may ask of the app beyond showing it and opening files or folders,
//   each `{ "name": "new-window" }` or `{ "name": "go-to", "input": "text" }` (an action's name:
//   letters, digits, `-` and `.`; its input: none, or one text). A launch that names another is
//   refused before the app sees it (docs/app-structure.md, "Launches"). Only for an app with a
//   window. Default none.
// - `opens`: the kinds of file or folder an open launch may name (T558,
//   docs/app-structure.md, "What an app opens"): MIME types, `inode/directory` for a folder,
//   `type/*` for every kind under a type (the only wildcard). An open launch for any other kind is
//   refused before any of the app's code runs, and the desktop entry lists them (`MimeType=`).
//   Only for an app with a window. Default none: the app opens nothing, and every open launch for
//   it is refused.
// - `opensWithin`: the one place whose files and folders the app opens (T630,
//   docs/app-structure.md, "What an app opens"), by a word: "home", the person's Home. An open
//   launch for a path outside it is refused before any of the app's code runs. Only beside
//   `opens`. Default none: any place.
// - `opensReadOnly`: true for an app that only shows the files a person gives it, from Files or in
//   an Open dialog (D239, T920): its desktop entry says so (service-files.mjs, `opensReadOnly`),
//   and an app in a sandbox then gets each file for reading alone. For the whole app, with or
//   without `opens`. Only for an app with a window. Default false: reading and saving.
// - `links`: the schemes of the links the app is opened with (T646,
//   docs/app-structure.md, "Links"): `["rouge-settings"]`. Only a scheme of LINK_SCHEMES, by the app
//   it belongs to: today Settings, for the links to its pages. An open with such a link reaches the
//   app as a launch of its own kind, and the desktop entry lists the scheme. Default none.
// - `languages`: the languages the app ships in, as BCP 47 writes them: `["en", "de", "ko"]`
//   (docs/making-an-app.md, "Languages"). A person's own language is shown only when it is one of
//   these, and the build fails while one of them has a text missing or out of date. Default none:
//   English, whatever files there are.
// - `helper`: the one compiled program the app's package carries (T2067, docs/app-helper.md):
//   `{ "name": "catalog-reader", "purpose": "Reads the catalog of apps" }`. Its source is the
//   folder of that name in the app's folder; the app finds the program with `appHelper()` of
//   @rouge-kit/system. `purpose` is one line for whoever reviews the app; nobody else is shown it.
//   Only for an app with a window. Default none.
// - `isListedInCanvas`: false for a package whose canvas entries stay out of the canvas's own list
//   (apps/canvas/README.md): they are shown when its folder is named. Default true. No app reads it.
// - `summary`: one line that says what the app does, in English: its desktop entry's comment and
//   the line under its name in a store (`kit-react package`, T656).
// - `description`: a few sentences, in English, on one line: the text of its page in a store.
// - `icon`: the app's icon, one SVG drawing, its path from the app's folder ("icon.svg"). A
//   package needs `summary`, `description` and `icon`. An app's files in the image have its icon too
//   (service-files.mjs, T869); nothing else reads them yet.
// - `permissions`: why the app wants a thing, shown where the person is asked (D204, D450; T2304):
//   `{ "microphone": { "reason": "To record voice messages" } }`. The words are those of
//   PERMISSIONS; `microphone` and `camera` also say that the app records or films. A reason is one
//   line in English, at most 120 characters, translated as the app's other texts are. It grants
//   nothing. `kit-react package` writes it into the package; an app in the image writes it nowhere.
//   Default none.
// - `playsSound`: true for an app that plays sound: `kit-react package` then asks the sandbox for the
//   sound server's socket. The same socket would carry recording, which stays shut until the person
//   says yes. Default false.
// - `usesAppsService`: true for an app of ours that asks the service that installs apps
//   (os/docs/apps-service.md): `kit-react package` then asks the sandbox for that service's socket, to
//   read, and nothing else. It gives nothing by itself: the image says which app the service answers.
//   An app it does not answer starts as any other. Only for an app with a window and an id under
//   `com.rougeos`. Default false.
// - `usesEnvironmentSessions`: true for Terminal, which attaches to the sessions of the development
//   environments: `kit-react package` then asks the sandbox for that one socket
//   (xdg-run/rouge-environments/sessions.sock), to read, and nothing else. As above, the image says who
//   is answered. Only `com.rougeos.Terminal`, with a window. Default false.
// - `hasSettings`: true for an app of ours that has settings of its own, shown on its page in Settings
//   (D578). Its Settings command and Command-comma then open that page where the app handles neither, on
//   our desktop, and `kit-react package` lets the sandbox call `com.rougeos.AppSettings`, which opens
//   the caller's own page and no other. Only for an app with a window and an id under `com.rougeos`.
//   Default false.
import { readFileSync, existsSync } from "node:fs";
import { join, resolve } from "node:path";

/** The namespace of our own apps' ids: the one place it is written. */
export const APP_ID_NAMESPACE = "com.rougeos";

/** Every field of the declaration. A package and an app's files in the image refuse any other
 *  (refuseUnknownFields): a new field is added here and in readDeclaration. */
export const DECLARED_FIELDS = ["id", "name", "summary", "description", "icon", "hasWindow", "usesNetwork", "hasSurfaces", "readsShellFeed", "takesSystemKeys", "readsAppStates", "locksScreen", "ordersSessionEnd", "drawsLock", "drawsPersonalSetup", "restoresApps", "showsAwakeApps", "showsAppMenus", "launcherSurface", "areaSurface", "questionSurface", "memorySurface", "bannerSurface", "menuSurface", "switcherSurface", "wordsSurface", "dockSurface", "reservingSurfaces", "minSize", "size", "titleBar", "isListedInCanvas", "languages", "runsWithoutWindow", "endsWhenHung", "actions", "opens", "opensWithin", "links", "opensReadOnly", "helper", "permissions", "playsSound", "usesAppsService", "usesEnvironmentSessions", "hasSettings"];

/** The one app whose package may ask for the environments' sessions: what is behind that socket is a
 *  shell. */
export const SESSIONS_APP = `${APP_ID_NAMESPACE}.Terminal`;

/** The words of kit.permissions (D450), in the order a package writes them. */
export const PERMISSIONS = ["microphone", "camera", "files", "notifications", "location"];

/** The longest a reason may be, in characters (not bytes), in every language. The system passes
 *  over a longer one. */
export const MAX_REASON = 120;

/** The id of a reason's message in the app's catalogs: written, not made from the English, so that
 *  a changed English leaves the translation as stale. */
export const reasonId = (word) => `kit.permissions.${word}.reason`;

/** Why `text` is not a reason the system shows, or undefined: what it passes over. */
export function reasonProblem(text) {
  if (!text.trim()) return "it is empty";
  if (/[\p{Cc}\u2028\u2029]/u.test(text)) return "it holds a line break or another control character";
  if (/[\u202A-\u202E\u2066-\u2069]/.test(text)) return "it holds a character that overrides the direction of text";
  const length = [...text].length;
  if (length > MAX_REASON) return `it is ${length} characters, over ${MAX_REASON}`;
  return undefined;
}

/** Where the helper `name` lies in the folder of an installed app. */
export const helperPath = (name) => `bin/${name}`;

/** The most kinds an app may declare in kit.opens: the native side's bound
 *  (crates/core/src/opens.rs, MAX_DECLARED), which refuses more and opens nothing. A test on each
 *  side reads the other's. */
export const MAX_OPENS = 256;

/** The schemes an app may declare in kit.links, each with the one app that may. A web page can hold a
 *  link of any scheme: which other apps may be opened by one is not decided, so no other is taken. */
export const LINK_SCHEMES = { "rouge-settings": `${APP_ID_NAMESPACE}.Settings` };

/** The places an app may declare in kit.opensWithin, by their words: those the native side knows
 *  (crates/core/src/opens.rs, Within::parse), which opens nothing for another. */
export const PLACES = ["home"];

/** The largest minimum size or first size a window may declare, in points, on either side. */
const MIN_SIZE_CAP = 10000;

/** A window's first size when neither its declaration nor a flag gives one, in points. */
export const DEFAULT_SIZE = [1000, 760];

/** One part of a MIME type, as RFC 6838 names them: a letter or digit, then at most 126 of
 *  letters, digits and `!#$&^_.+-`. */
const MIME_PART = /^[A-Za-z0-9][A-Za-z0-9!#$&^_.+-]{0,126}$/;

/** Why `kind` is not a kind an app may declare it opens, or undefined: `type/subtype` or
 *  `type/*`, each part as RFC 6838 names them. */
export function kindProblem(kind) {
  if (typeof kind !== "string") return "it is not a string";
  const parts = kind.split("/");
  if (parts.length !== 2) return "it is not type/subtype";
  if (!MIME_PART.test(parts[0])) return `its type ${parts[0] === "*" ? "is a wildcard: type/* is the only one" : "is not a MIME type's (letters, digits and !#$&^_.+-, at most 127)"}`;
  if (parts[1] !== "*" && !MIME_PART.test(parts[1])) return "its subtype is not a MIME type's (letters, digits and !#$&^_.+-, at most 127), nor *";
  return undefined;
}

const isSide = (v) => Number.isInteger(v) && v >= 1 && v <= MIN_SIZE_CAP;

/**
 * Why `id` is not a valid application id, or undefined when it is. Flatpak's rules: at most 255
 * characters; at least three elements separated by dots; each element not empty, of ASCII
 * letters, digits, `_` and `-`, and not starting with a digit; `-` only in the last element.
 */
export function appIdProblem(id) {
  if (typeof id !== "string" || id === "") return "it is not a string";
  if (id.length > 255) return "it is longer than 255 characters";
  const parts = id.split(".");
  if (parts.length < 3) return "it has fewer than three elements separated by dots";
  for (const [i, p] of parts.entries()) {
    if (p === "") return "an element is empty";
    if (/^[0-9]/.test(p)) return `the element ${p} starts with a digit`;
    if (!/^[A-Za-z0-9_-]+$/.test(p)) return `the element ${p} has a character other than letters, digits, _ and -`;
    if (p.includes("-") && i < parts.length - 1) return `the element ${p} has a - and is not the last`;
  }
  return unitNameProblem(id);
}

/** A string escaped as systemd escapes a unit name (kit_core::launch::systemd_escape): ASCII
 *  letters, digits, `:`, `_` and `.` kept (but a `.` first), `/` written `-`, every other byte
 *  `\xNN`. */
export function systemdEscape(s) {
  let out = "";
  for (const [i, b] of [...Buffer.from(s, "utf8")].entries()) {
    const c = String.fromCharCode(b);
    if (c === "/") out += "-";
    else if (c === "." && i === 0) out += "\\x2e";
    else if (/[A-Za-z0-9:_.]/.test(c)) out += c;
    else out += `\\x${b.toString(16).padStart(2, "0")}`;
  }
  return out;
}

/** The longest a unit's name may be, in bytes (systemd's own bound). */
const MAX_UNIT_NAME_BYTES = 255;

/** The user unit of the app `id` (kit_core::launch::unit_name). */
export function unitName(id) {
  return `app-${systemdEscape(id)}.service`;
}

/** Why the app `id`'s user unit could not be named, or undefined: its name, escaped, over
 *  systemd's bound. */
export function unitNameProblem(id) {
  const bytes = Buffer.byteLength(unitName(id), "utf8");
  if (bytes > MAX_UNIT_NAME_BYTES) return `its user unit's name (app-ID.service, the id escaped as systemd escapes it) would be ${bytes} bytes, over systemd's ${MAX_UNIT_NAME_BYTES}`;
  return undefined;
}

/**
 * The declaration of the app in `dir` (its package.json's `kit` section), checked; an empty one
 * when there is no package.json or no section. Throws on an invalid id or field.
 */
export function readDeclaration(dir = process.cwd()) {
  const file = join(resolve(dir), "package.json");
  if (!existsSync(file)) return {};
  const kit = JSON.parse(readFileSync(file, "utf8")).kit;
  if (kit === undefined) return {};
  if (typeof kit !== "object" || kit === null) throw new Error(`${file}: "kit" must be an object`);
  if (kit.id !== undefined) {
    const problem = appIdProblem(kit.id);
    if (problem) throw new Error(`${file}: kit.id ${JSON.stringify(kit.id)} is not an application id: ${problem}`);
  }
  if (kit.name !== undefined && typeof kit.name !== "string") throw new Error(`${file}: kit.name must be a string`);
  if (kit.summary !== undefined && typeof kit.summary !== "string") throw new Error(`${file}: kit.summary must be a string`);
  if (kit.description !== undefined && typeof kit.description !== "string") throw new Error(`${file}: kit.description must be a string`);
  if (kit.icon !== undefined && (typeof kit.icon !== "string" || !kit.icon.endsWith(".svg") || kit.icon.startsWith("/") || kit.icon.split("/").includes(".."))) {
    throw new Error(`${file}: kit.icon must be the path of an SVG drawing in the app's folder ("icon.svg")`);
  }
  if (kit.hasWindow !== undefined && typeof kit.hasWindow !== "boolean") throw new Error(`${file}: kit.hasWindow must be true or false`);
  if (kit.usesNetwork !== undefined && typeof kit.usesNetwork !== "boolean") throw new Error(`${file}: kit.usesNetwork must be true or false`);
  if (kit.hasSurfaces !== undefined && typeof kit.hasSurfaces !== "boolean") throw new Error(`${file}: kit.hasSurfaces must be true or false`);
  if (kit.hasSurfaces === false && kit.hasWindow !== false) throw new Error(`${file}: kit.hasSurfaces is false only for an app without a window (kit.hasWindow false)`);
  if (kit.readsShellFeed !== undefined && typeof kit.readsShellFeed !== "boolean") throw new Error(`${file}: kit.readsShellFeed must be true or false`);
  if (kit.readsShellFeed === true && kit.hasWindow !== false) throw new Error(`${file}: kit.readsShellFeed is only for a piece of the desktop (kit.hasWindow false)`);
  if (kit.endsWhenHung !== undefined && typeof kit.endsWhenHung !== "boolean") throw new Error(`${file}: kit.endsWhenHung must be true or false`);
  if (kit.endsWhenHung === true && kit.hasWindow !== false) throw new Error(`${file}: kit.endsWhenHung is only for a piece of the desktop (kit.hasWindow false); an app that hangs is the person's to end`);
  if (kit.takesSystemKeys !== undefined && typeof kit.takesSystemKeys !== "boolean") throw new Error(`${file}: kit.takesSystemKeys must be true or false`);
  if (kit.takesSystemKeys === true && kit.readsShellFeed !== true) throw new Error(`${file}: kit.takesSystemKeys comes on the compositor's feed, so it needs kit.readsShellFeed`);
  if (kit.locksScreen !== undefined && typeof kit.locksScreen !== "boolean") throw new Error(`${file}: kit.locksScreen must be true or false`);
  if (kit.locksScreen === true && kit.readsShellFeed !== true) throw new Error(`${file}: kit.locksScreen is asked for on the compositor's feed, so it needs kit.readsShellFeed`);
  if (kit.ordersSessionEnd !== undefined && typeof kit.ordersSessionEnd !== "boolean") throw new Error(`${file}: kit.ordersSessionEnd must be true or false`);
  if (kit.ordersSessionEnd === true && kit.readsShellFeed !== true) throw new Error(`${file}: kit.ordersSessionEnd is said on the compositor's feed, so it needs kit.readsShellFeed`);
  if (kit.drawsLock !== undefined && typeof kit.drawsLock !== "boolean") throw new Error(`${file}: kit.drawsLock must be true or false`);
  if (kit.drawsLock === true && kit.hasWindow !== false) throw new Error(`${file}: kit.drawsLock is only for a piece of the desktop (kit.hasWindow false)`);
  if (kit.drawsLock === true && kit.readsShellFeed === true) throw new Error(`${file}: kit.drawsLock: the piece that draws the locked screen is told nothing else, so it has no kit.readsShellFeed`);
  if (kit.drawsPersonalSetup !== undefined && typeof kit.drawsPersonalSetup !== "boolean") throw new Error(`${file}: kit.drawsPersonalSetup must be true or false`);
  if (kit.drawsPersonalSetup === true && kit.hasWindow !== false) throw new Error(`${file}: kit.drawsPersonalSetup is only for a piece of the desktop (kit.hasWindow false)`);
  if (kit.drawsPersonalSetup === true && (kit.readsShellFeed === true || kit.drawsLock === true)) throw new Error(`${file}: kit.drawsPersonalSetup: personal setup's program has a line of its own, so it has neither kit.readsShellFeed nor kit.drawsLock`);
  if (kit.restoresApps !== undefined && typeof kit.restoresApps !== "boolean") throw new Error(`${file}: kit.restoresApps must be true or false`);
  if (kit.restoresApps === true && kit.readsShellFeed !== true) throw new Error(`${file}: kit.restoresApps is told on the compositor's feed which apps to start, so it needs kit.readsShellFeed`);
  if (kit.showsAwakeApps !== undefined && typeof kit.showsAwakeApps !== "boolean") throw new Error(`${file}: kit.showsAwakeApps must be true or false`);
  if (kit.showsAwakeApps === true && kit.readsShellFeed !== true) throw new Error(`${file}: kit.showsAwakeApps is told on the compositor's feed what keeps the screen on, so it needs kit.readsShellFeed`);
  if (kit.readsAppStates !== undefined && typeof kit.readsAppStates !== "boolean") throw new Error(`${file}: kit.readsAppStates must be true or false`);
  if (kit.readsAppStates === true && kit.readsShellFeed !== true) throw new Error(`${file}: kit.readsAppStates comes on the compositor's feed, so it needs kit.readsShellFeed`);
  if (kit.showsAppMenus !== undefined && typeof kit.showsAppMenus !== "boolean") throw new Error(`${file}: kit.showsAppMenus must be true or false`);
  if (kit.showsAppMenus === true && kit.readsShellFeed !== true) throw new Error(`${file}: kit.showsAppMenus is told on the compositor's feed where the menus are, so it needs kit.readsShellFeed`);
  if (kit.launcherSurface !== undefined) {
    if (typeof kit.launcherSurface !== "string" || !/^[A-Za-z0-9-]{1,64}$/.test(kit.launcherSurface)) throw new Error(`${file}: kit.launcherSurface must be a shell surface's name (letters, digits and -, at most 64)`);
    if (kit.readsShellFeed !== true) throw new Error(`${file}: kit.launcherSurface is told on the compositor's feed what became of it, so it needs kit.readsShellFeed`);
    if (kit.id === undefined) throw new Error(`${file}: kit.launcherSurface is known to the compositor by the app's id and its name, so it needs kit.id`);
  }
  if (kit.switcherSurface !== undefined) {
    if (typeof kit.switcherSurface !== "string" || !/^[A-Za-z0-9-]{1,64}$/.test(kit.switcherSurface)) throw new Error(`${file}: kit.switcherSurface must be a shell surface's name (letters, digits and -, at most 64)`);
    if (kit.readsShellFeed !== true) throw new Error(`${file}: kit.switcherSurface is told of a choice on the compositor's feed, so it needs kit.readsShellFeed`);
    if (kit.id === undefined) throw new Error(`${file}: kit.switcherSurface is known to the compositor by the app's id and its name, so it needs kit.id`);
  }
  if (kit.wordsSurface !== undefined) {
    if (typeof kit.wordsSurface !== "string" || !/^[A-Za-z0-9-]{1,64}$/.test(kit.wordsSurface)) throw new Error(`${file}: kit.wordsSurface must be a shell surface's name (letters, digits and -, at most 64)`);
    if (kit.readsShellFeed !== true) throw new Error(`${file}: kit.wordsSurface is told of the words on the compositor's feed, so it needs kit.readsShellFeed`);
    if (kit.id === undefined) throw new Error(`${file}: kit.wordsSurface is known to the compositor by the app's id and its name, so it needs kit.id`);
  }
  if (kit.dockSurface !== undefined) {
    if (typeof kit.dockSurface !== "string" || !/^[A-Za-z0-9-]{1,64}$/.test(kit.dockSurface)) throw new Error(`${file}: kit.dockSurface must be a shell surface's name (letters, digits and -, at most 64)`);
    if (kit.readsShellFeed !== true) throw new Error(`${file}: kit.dockSurface is told of the windows on the compositor's feed, so it needs kit.readsShellFeed`);
    if (kit.id === undefined) throw new Error(`${file}: kit.dockSurface is known to the compositor by the app's id and its name, so it needs kit.id`);
  }
  if (kit.areaSurface !== undefined) {
    if (typeof kit.areaSurface !== "string" || !/^[A-Za-z0-9-]{1,64}$/.test(kit.areaSurface)) throw new Error(`${file}: kit.areaSurface must be a shell surface's name (letters, digits and -, at most 64)`);
    if (kit.readsShellFeed !== true) throw new Error(`${file}: kit.areaSurface is asked for on the compositor's feed, so it needs kit.readsShellFeed`);
    if (kit.id === undefined) throw new Error(`${file}: kit.areaSurface is known to the compositor by the app's id and its name, so it needs kit.id`);
  }
  if (kit.questionSurface !== undefined) {
    if (typeof kit.questionSurface !== "string" || !/^[A-Za-z0-9-]{1,64}$/.test(kit.questionSurface)) throw new Error(`${file}: kit.questionSurface must be a shell surface's name (letters, digits and -, at most 64)`);
    if (kit.readsShellFeed !== true) throw new Error(`${file}: kit.questionSurface is told on the compositor's feed when it may be seen, so it needs kit.readsShellFeed`);
    if (kit.id === undefined) throw new Error(`${file}: kit.questionSurface is known to the compositor by the app's id and its name, so it needs kit.id`);
  }
  if (kit.memorySurface !== undefined) {
    if (typeof kit.memorySurface !== "string" || !/^[A-Za-z0-9-]{1,64}$/.test(kit.memorySurface)) throw new Error(`${file}: kit.memorySurface must be a shell surface's name (letters, digits and -, at most 64)`);
    if (kit.readsShellFeed !== true) throw new Error(`${file}: kit.memorySurface is told on the compositor's feed what is paused, so it needs kit.readsShellFeed`);
    if (kit.id === undefined) throw new Error(`${file}: kit.memorySurface is known to the compositor by the app's id and its name, so it needs kit.id`);
  }
  if (kit.bannerSurface !== undefined) {
    if (typeof kit.bannerSurface !== "string" || !/^[A-Za-z0-9-]{1,64}$/.test(kit.bannerSurface)) throw new Error(`${file}: kit.bannerSurface must be a shell surface's name (letters, digits and -, at most 64)`);
    if (kit.readsShellFeed !== true) throw new Error(`${file}: kit.bannerSurface is told of its key on the compositor's feed, so it needs kit.readsShellFeed`);
    if (kit.id === undefined) throw new Error(`${file}: kit.bannerSurface is known to the compositor by the app's id and its name, so it needs kit.id`);
  }
  if (kit.menuSurface !== undefined) {
    if (typeof kit.menuSurface !== "string" || !/^[A-Za-z0-9-]{1,64}$/.test(kit.menuSurface)) throw new Error(`${file}: kit.menuSurface must be a shell surface's name (letters, digits and -, at most 64)`);
    if (kit.hasWindow !== false) throw new Error(`${file}: kit.menuSurface is only for a piece of the desktop (kit.hasWindow false)`);
    if (kit.id === undefined) throw new Error(`${file}: kit.menuSurface is known to the compositor by the app's id and its name, so it needs kit.id`);
  }
  if (kit.reservingSurfaces !== undefined) {
    if (!Array.isArray(kit.reservingSurfaces) || kit.reservingSurfaces.length === 0 || kit.reservingSurfaces.some((name) => typeof name !== "string" || !/^[A-Za-z0-9-]{1,64}$/.test(name))) throw new Error(`${file}: kit.reservingSurfaces must be a list of shell surfaces' names (letters, digits and -, at most 64)`);
    if (kit.hasWindow !== false) throw new Error(`${file}: kit.reservingSurfaces is only for a piece of the desktop (kit.hasWindow false)`);
    if (kit.id === undefined) throw new Error(`${file}: kit.reservingSurfaces are known to the compositor by the app's id and their names, so they need kit.id`);
    if (kit.drawsLock === true) throw new Error(`${file}: kit.reservingSurfaces: the piece that draws the locked screen keeps no space from windows (kit.drawsLock)`);
  }
  if (kit.isListedInCanvas !== undefined && typeof kit.isListedInCanvas !== "boolean") throw new Error(`${file}: kit.isListedInCanvas must be true or false`);
  if (kit.runsWithoutWindow !== undefined && typeof kit.runsWithoutWindow !== "boolean") throw new Error(`${file}: kit.runsWithoutWindow must be true or false`);
  if (kit.runsWithoutWindow === true && kit.hasWindow === false) throw new Error(`${file}: kit.runsWithoutWindow is for an app with a window (kit.hasWindow is false)`);
  if (kit.actions !== undefined) {
    if (!Array.isArray(kit.actions)) throw new Error(`${file}: kit.actions must be a list of { "name": ..., "input"?: "text" }`);
    if (kit.hasWindow === false) throw new Error(`${file}: kit.actions is for an app with a window (kit.hasWindow is false)`);
    const seen = new Set();
    for (const a of kit.actions) {
      if (typeof a !== "object" || a === null || typeof a.name !== "string") throw new Error(`${file}: each of kit.actions is { "name": ..., "input"?: "text" }`);
      if (!/^[A-Za-z0-9.-]{1,255}$/.test(a.name)) throw new Error(`${file}: kit.actions: ${JSON.stringify(a.name)} is not an action's name (letters, digits, - and ., at most 255)`);
      if (a.input !== undefined && a.input !== "text") throw new Error(`${file}: kit.actions: ${a.name}'s input is "text" or none`);
      if (Object.keys(a).some((k) => k !== "name" && k !== "input")) throw new Error(`${file}: kit.actions: ${a.name} has a field other than name and input`);
      if (seen.has(a.name)) throw new Error(`${file}: kit.actions: ${a.name} is named twice`);
      seen.add(a.name);
    }
  }
  if (kit.opens !== undefined) {
    if (!Array.isArray(kit.opens)) throw new Error(`${file}: kit.opens must be a list of MIME types ("inode/directory" for a folder, "image/*" for every image)`);
    if (kit.hasWindow === false) throw new Error(`${file}: kit.opens is for an app with a window (kit.hasWindow is false)`);
    if (kit.opens.length > MAX_OPENS) throw new Error(`${file}: kit.opens names ${kit.opens.length} kinds; an app declares at most ${MAX_OPENS}`);
    const seen = new Set();
    for (const k of kit.opens) {
      const problem = kindProblem(k);
      if (problem) throw new Error(`${file}: kit.opens: ${JSON.stringify(k)} is not a MIME type: ${problem}`);
      if (/^x-scheme-handler\//i.test(k)) throw new Error(`${file}: kit.opens: ${k} is a scheme of links, not a kind of file: kit.links names those`);
      // Kinds are named in any case (RFC 6838): kept as written, compared without it.
      if (seen.has(k.toLowerCase())) throw new Error(`${file}: kit.opens: ${k} is named twice`);
      seen.add(k.toLowerCase());
    }
  }
  if (kit.opensWithin !== undefined) {
    if (!PLACES.includes(kit.opensWithin)) throw new Error(`${file}: kit.opensWithin must be ${PLACES.map((p) => JSON.stringify(p)).join(" or ")}, not ${JSON.stringify(kit.opensWithin)}`);
    if (!kit.opens?.length) throw new Error(`${file}: kit.opensWithin is for an app that opens files or folders (kit.opens names none)`);
  }
  if (kit.languages !== undefined) {
    const isTag = (l) => { try { return Intl.getCanonicalLocales(l)[0] === l; } catch { return false; } };
    if (!Array.isArray(kit.languages) || !kit.languages.every((l) => typeof l === "string" && isTag(l))) throw new Error(`${file}: kit.languages must be a list of languages as BCP 47 writes them (["en", "de", "pt-BR"])`);
  }
  if (kit.opensReadOnly !== undefined && typeof kit.opensReadOnly !== "boolean") throw new Error(`${file}: kit.opensReadOnly must be true or false`);
  if (kit.opensReadOnly === true && kit.hasWindow === false) throw new Error(`${file}: kit.opensReadOnly is for an app with a window (kit.hasWindow is false)`);
  if (kit.links !== undefined) {
    if (!Array.isArray(kit.links)) throw new Error(`${file}: kit.links must be a list of schemes ("rouge-settings")`);
    if (!kit.links.length) throw new Error(`${file}: kit.links names no scheme: leave it out`);
    if (kit.hasWindow === false) throw new Error(`${file}: kit.links is for an app with a window (kit.hasWindow is false)`);
    for (const [i, scheme] of kit.links.entries()) {
      const owner = typeof scheme === "string" && Object.hasOwn(LINK_SCHEMES, scheme) ? LINK_SCHEMES[scheme] : undefined;
      if (!owner) throw new Error(`${file}: kit.links: ${JSON.stringify(scheme)} is not a scheme an app may take: ${Object.keys(LINK_SCHEMES).join(", ")}`);
      if (kit.id !== owner) throw new Error(`${file}: kit.links: ${scheme} belongs to ${owner}`);
      if (kit.links.indexOf(scheme) !== i) throw new Error(`${file}: kit.links: ${scheme} is named twice`);
    }
  }
  if (kit.playsSound !== undefined && typeof kit.playsSound !== "boolean") throw new Error(`${file}: kit.playsSound must be true or false`);
  if (kit.hasSettings !== undefined && typeof kit.hasSettings !== "boolean") throw new Error(`${file}: kit.hasSettings must be true or false`);
  if (kit.hasSettings === true && kit.hasWindow === false) throw new Error(`${file}: kit.hasSettings is for an app with a window (kit.hasWindow is false)`);
  if (kit.hasSettings === true && !kit.id?.startsWith(`${APP_ID_NAMESPACE}.`)) throw new Error(`${file}: kit.hasSettings is for our own apps, whose id begins with ${APP_ID_NAMESPACE}.`);
  if (kit.usesAppsService !== undefined && typeof kit.usesAppsService !== "boolean") throw new Error(`${file}: kit.usesAppsService must be true or false`);
  if (kit.usesAppsService === true && kit.hasWindow === false) throw new Error(`${file}: kit.usesAppsService is for an app with a window (kit.hasWindow is false)`);
  if (kit.usesAppsService === true && !kit.id?.startsWith(`${APP_ID_NAMESPACE}.`)) throw new Error(`${file}: kit.usesAppsService is for our own apps, whose id begins with ${APP_ID_NAMESPACE}.`);
  if (kit.usesEnvironmentSessions !== undefined && typeof kit.usesEnvironmentSessions !== "boolean") throw new Error(`${file}: kit.usesEnvironmentSessions must be true or false`);
  if (kit.usesEnvironmentSessions === true && kit.hasWindow === false) throw new Error(`${file}: kit.usesEnvironmentSessions is for an app with a window (kit.hasWindow is false)`);
  if (kit.usesEnvironmentSessions === true && kit.id !== SESSIONS_APP) throw new Error(`${file}: kit.usesEnvironmentSessions is for ${SESSIONS_APP} alone`);
  if (kit.helper !== undefined) {
    const { name, purpose, ...more } = kit.helper ?? {};
    if (typeof name !== "string" || !/^[a-z][a-z0-9]*(-[a-z0-9]+)*$/.test(name) || name.length > 32) throw new Error(`${file}: kit.helper.name must be small letters, digits and single hyphens, at most 32 ("catalog-reader")`);
    if (typeof purpose !== "string" || !purpose.trim() || /[\r\n]/.test(purpose)) throw new Error(`${file}: kit.helper.purpose must be one line that says what ${name} is for`);
    if (Object.keys(more).length) throw new Error(`${file}: kit.helper has a field other than name and purpose: ${Object.keys(more).join(", ")}`);
    if (kit.hasWindow === false) throw new Error(`${file}: kit.helper is for an app with a window (kit.hasWindow is false)`);
  }
  if (kit.permissions !== undefined) {
    const isObject = (v) => typeof v === "object" && v !== null && !Array.isArray(v);
    if (!isObject(kit.permissions)) throw new Error(`${file}: kit.permissions must be an object, such as { "microphone": { "reason": "To record voice messages" } }`);
    for (const [word, said] of Object.entries(kit.permissions)) {
      if (!PERMISSIONS.includes(word)) throw new Error(`${file}: kit.permissions.${word}: no permission has this name; the names are ${PERMISSIONS.join(", ")}`);
      if (!isObject(said) || typeof said.reason !== "string") throw new Error(`${file}: kit.permissions.${word} must be { "reason": "why the app wants it" }`);
      const more = Object.keys(said).filter((k) => k !== "reason");
      if (more.length) throw new Error(`${file}: kit.permissions.${word} has a field other than reason: ${more.join(", ")}`);
      const problem = reasonProblem(said.reason);
      if (problem) throw new Error(`${file}: kit.permissions.${word}.reason: ${problem}`);
    }
  }
  for (const field of ["minSize", "size"]) {
    const v = kit[field];
    if (v === undefined) continue;
    if (!Array.isArray(v) || v.length !== 2 || !v.every(isSide)) {
      throw new Error(`${file}: kit.${field} must be [width, height] in points, two whole numbers from 1 to ${MIN_SIZE_CAP}`);
    }
    if (kit.hasWindow === false) throw new Error(`${file}: kit.${field} is for an app with a window (kit.hasWindow is false)`);
  }
  if (kit.size && kit.minSize && (kit.size[0] < kit.minSize[0] || kit.size[1] < kit.minSize[1])) {
    throw new Error(`${file}: kit.size [${kit.size}] is smaller than kit.minSize [${kit.minSize}] on a side: the first size is at least the smallest`);
  }
  if (kit.titleBar !== undefined) {
    if (kit.titleBar !== "shown" && kit.titleBar !== "hidden") throw new Error(`${file}: kit.titleBar must be "shown" or "hidden", not ${JSON.stringify(kit.titleBar)}`);
    if (kit.hasWindow === false) throw new Error(`${file}: kit.titleBar is for an app with a window (kit.hasWindow is false)`);
  }
  return {
    id: kit.id, name: kit.name, hasWindow: kit.hasWindow ?? true, hasSurfaces: kit.hasSurfaces ?? true,
    ...(kit.usesNetwork ? { usesNetwork: true } : {}),
    readsShellFeed: kit.readsShellFeed ?? false, takesSystemKeys: kit.takesSystemKeys ?? false, runsWithoutWindow: kit.runsWithoutWindow ?? false,
    ...(kit.endsWhenHung ? { endsWhenHung: true } : {}),
    ...(kit.locksScreen ? { locksScreen: true } : {}),
    ...(kit.ordersSessionEnd ? { ordersSessionEnd: true } : {}),
    ...(kit.drawsLock ? { drawsLock: true } : {}),
    ...(kit.drawsPersonalSetup ? { drawsPersonalSetup: true } : {}),
    ...(kit.restoresApps ? { restoresApps: true } : {}),
    ...(kit.showsAwakeApps ? { showsAwakeApps: true } : {}),
    ...(kit.readsAppStates ? { readsAppStates: true } : {}),
    ...(kit.showsAppMenus ? { showsAppMenus: true } : {}),
    ...(kit.launcherSurface ? { launcherSurface: kit.launcherSurface } : {}),
    ...(kit.switcherSurface ? { switcherSurface: kit.switcherSurface } : {}),
    ...(kit.wordsSurface ? { wordsSurface: kit.wordsSurface } : {}),
    ...(kit.dockSurface ? { dockSurface: kit.dockSurface } : {}),
    ...(kit.areaSurface ? { areaSurface: kit.areaSurface } : {}),
    ...(kit.questionSurface ? { questionSurface: kit.questionSurface } : {}),
    ...(kit.memorySurface ? { memorySurface: kit.memorySurface } : {}),
    ...(kit.bannerSurface ? { bannerSurface: kit.bannerSurface } : {}),
    ...(kit.menuSurface ? { menuSurface: kit.menuSurface } : {}),
    ...(kit.reservingSurfaces ? { reservingSurfaces: [...kit.reservingSurfaces] } : {}),
    ...(kit.summary ? { summary: kit.summary } : {}),
    ...(kit.description ? { description: kit.description } : {}),
    ...(kit.icon ? { icon: kit.icon } : {}),
    ...(kit.minSize ? { minSize: [kit.minSize[0], kit.minSize[1]] } : {}),
    ...(kit.size ? { size: [kit.size[0], kit.size[1]] } : {}),
    ...(kit.titleBar ? { titleBar: kit.titleBar } : {}),
    ...(kit.opens?.length ? { opens: [...kit.opens] } : {}),
    ...(kit.opensWithin ? { opensWithin: kit.opensWithin } : {}),
    ...(kit.opensReadOnly ? { opensReadOnly: true } : {}),
    ...(kit.languages ? { languages: [...kit.languages] } : {}),
    ...(kit.links ? { links: [...kit.links] } : {}),
    ...(kit.permissions ? { permissions: Object.fromEntries(PERMISSIONS.filter((word) => Object.hasOwn(kit.permissions, word)).map((word) => [word, { reason: kit.permissions[word].reason }])) } : {}),
    ...(kit.helper ? { helper: { name: kit.helper.name, purpose: kit.helper.purpose } } : {}),
    ...(kit.playsSound ? { playsSound: true } : {}),
    ...(kit.usesAppsService ? { usesAppsService: true } : {}),
    ...(kit.usesEnvironmentSessions ? { usesEnvironmentSessions: true } : {}),
    ...(kit.hasSettings ? { hasSettings: true } : {}),
    ...(kit.actions?.length ? { actions: kit.actions.map((a) => ({ name: a.name, ...(a.input ? { input: a.input } : {}) })) } : {}),
  };
}

/** Refuses a field of `kit`, the section of the package.json `file`, that is none of the declaration's:
 *  a misspelt `opensReadOnly` would leave an app able to save, with nobody told (T920). */
export function refuseUnknownFields(file, kit) {
  for (const key of Object.keys(kit)) {
    if (!DECLARED_FIELDS.includes(key)) throw new Error(`${file}: kit.${key} is not a field of the declaration (${DECLARED_FIELDS.join(", ")})`);
  }
}

/**
 * The window's first size and title bar: a launcher's own (`--size WxH`, `--title-bar`, or a
 * launcher's `launch({ size, titleBar })`) first, then the declaration's (`kit.size`,
 * `kit.titleBar`), then, for the title bar only, `envTitleBar` (KIT_TITLE_BAR, as before the
 * field), then kit's default: `{ size: [width, height], titleBar: "shown" | "hidden" | undefined }`
 * (undefined: the native module's default, shown). Throws on a flag that is malformed.
 */
export function windowOf(decl, { size, titleBar } = {}, envTitleBar = undefined) {
  let first = decl.size ?? DEFAULT_SIZE;
  if (size !== undefined) {
    const m = /^([0-9]+)x([0-9]+)$/.exec(String(size));
    const wh = m ? [Number(m[1]), Number(m[2])] : undefined;
    if (!wh || !wh.every(isSide)) throw new Error(`--size: expected WIDTHxHEIGHT in points, two whole numbers from 1 to ${MIN_SIZE_CAP}, got ${JSON.stringify(size)}`);
    first = wh;
  }
  if (titleBar !== undefined && titleBar !== "shown" && titleBar !== "hidden") throw new Error(`--title-bar: expected "shown" or "hidden", got ${JSON.stringify(titleBar)}`);
  return { size: [first[0], first[1]], titleBar: titleBar ?? decl.titleBar ?? envTitleBar };
}

/**
 * Sets what the native module reads from the declaration (kit_core::backend::WindowSpec):
 * KIT_APP_ID (with `.Devel` in dev mode), KIT_SHELL for an app without a window, KIT_TITLE from the
 * name when none is set, KIT_ENDS_WHEN_HUNG for a piece that ends itself when it hangs,
 * KIT_MIN_SIZE from the minimum size, KIT_RUNS_WITHOUT_WINDOW for an app that runs without one,
 * KIT_HAS_SETTINGS for an app with settings of its own,
 * KIT_OPENS, the kinds it opens, separated by commas, and KIT_OPENS_WITHIN, the place it opens them
 * in, and KIT_LINKS, the schemes of the links it takes (the launcher's own channel to the native
 * module: the declaration is the only place an app states them). KIT_APP_HELPER is the path of the
 * app's helper, for `appHelper()`: the program in the app's folder `dir`, as a package holds it, or
 * in a checkout what cargo built of it. Where neither is there it is not set.
 */
export function applyDeclaration(decl, { dev = false, dir = process.cwd() } = {}) {
  if (decl.id) process.env.KIT_APP_ID = dev ? `${decl.id}.Devel` : decl.id;
  if (decl.hasWindow === false) process.env.KIT_SHELL = "1";
  if (decl.name && process.env.KIT_TITLE === undefined) process.env.KIT_TITLE = decl.name;
  if (decl.minSize) process.env.KIT_MIN_SIZE = `${decl.minSize[0]}x${decl.minSize[1]}`;
  else delete process.env.KIT_MIN_SIZE;
  if (decl.runsWithoutWindow) process.env.KIT_RUNS_WITHOUT_WINDOW = "1";
  else delete process.env.KIT_RUNS_WITHOUT_WINDOW;
  if (decl.hasSettings) process.env.KIT_HAS_SETTINGS = "1";
  else delete process.env.KIT_HAS_SETTINGS;
  if (decl.endsWhenHung) process.env.KIT_ENDS_WHEN_HUNG = "1";
  else delete process.env.KIT_ENDS_WHEN_HUNG;
  if (decl.opens) process.env.KIT_OPENS = decl.opens.join(",");
  else delete process.env.KIT_OPENS;
  if (decl.opensWithin) process.env.KIT_OPENS_WITHIN = decl.opensWithin;
  else delete process.env.KIT_OPENS_WITHIN;
  if (decl.links?.length) process.env.KIT_LINKS = decl.links.join(",");
  else delete process.env.KIT_LINKS;
  const { name } = decl.helper ?? {};
  const helper = name && [helperPath(name), `${name}/target/release/${name}`].map((path) => resolve(dir, path)).find((path) => existsSync(path));
  if (helper) process.env.KIT_APP_HELPER = helper;
  else delete process.env.KIT_APP_HELPER;
}

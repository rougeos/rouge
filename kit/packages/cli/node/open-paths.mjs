// The paths a start opens, from its command line (`kit-react start --open PATH ...`, or
// `--files PATH...`; T558, docs/proposals/opens.md, "kit-react start --open PATH"). They are the
// paths the session bus would carry for the same open: nothing of them is folded here, so that
// `/a/link/../x` names what the file system says it names (the link followed, then `..`), not
// `/a/x`.
//
// - `--open PATH` names one path, and may be given again. `--files` is the last of the start's
//   own flags: every argument after it is a path, none at all included. It is what a desktop
//   entry's `%F` is written after (service-files.mjs), which a launcher replaces with as many
//   paths as it opens, none for a plain start; so no backend flags follow it.
// - An absolute path is taken as written, a slash at its end kept.
// - A relative one is the folder the start was made in, a `/`, and the path as written.
// - The argument after an option that takes a value (VALUE_OPTIONS) is its value, never read as
//   an option: `--app --open` is the folder `--open`.
// - `--open` with no path after it, an empty path, and a path after `--open` that begins with
//   `--` (a flag taken for a path) are refused, each with its own line. After `--files` a name
//   that begins with `--` is a path like any other.
// - A path holding U+FFFD is refused. An app is given names as text, so a name that is not valid
//   UTF-8 is refused on every route (on the bus, `NotText`), and Node decodes the command line
//   with U+FFFD where a byte does not decode: such a path may stand for a name that is not text,
//   or not be the name on disk at all. That refuses on this route the rare real U+FFFD in a name,
//   which an open on the bus, whose URIs escape every byte, delivers as it is. Node decodes the
//   current folder's name the same way, so a relative path from a folder whose name holds U+FFFD
//   is refused too; an absolute one is taken from there. `--app`'s folder follows both rules.
//
// What kinds the app opens, and whether each path is one, the native module checks next, with the
// rules an open on the bus is checked by (kit_core::opens).

const REPLACEMENT = "\uFFFD";

/** The options of kit-react's commands that take a value. The argument after one is its value,
 *  whatever it looks like, never an option of its own (`--bundle --new-instance` names a bundle,
 *  and starts no instance of its own). Every reader of a command line goes through this table
 *  (readArgs): the split at `--files` and `--`, the paths, the start again's rewrite, and
 *  cli.mjs's `opt` and `flag`. */
export const VALUE_OPTIONS = new Set(["--app", "--bundle", "--size", "--title-bar", "--open", "--entry", "--css", "--out", "--id", "--name", "--installed", "--launcher", "--order", "--framework", "--arch"]);

/** A command's arguments read with VALUE_OPTIONS: its own, in order, each with its index `at`
 *  (`{ name, value }` for an option that takes a value, the value undefined when the line ends
 *  first; `{ name }` for a flag; `{ value }` for any other argument); where its own end (`end`,
 *  at `--files` or `--`); the paths after `--files`, every argument there, a `--` too; and the
 *  backend's flags after `--`. */
export function readArgs(argv) {
  const items = [];
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--files") return { items, end: i, files: argv.slice(i + 1), backendArgs: [] };
    if (a === "--") return { items, end: i, files: [], backendArgs: argv.slice(i + 1) };
    if (VALUE_OPTIONS.has(a)) {
      items.push({ name: a, value: argv[i + 1], at: i });
      i++;
    } else if (a.startsWith("--")) items.push({ name: a, at: i });
    else items.push({ value: a, at: i });
  }
  return { items, end: argv.length, files: [], backendArgs: [] };
}

/** A start's arguments (after `start`) split: its own options, the paths after `--files` (none
 *  when it is not given), and the backend's flags after `--` (readArgs). */
export function splitStart(argv) {
  const { end, files, backendArgs } = readArgs(argv);
  return { own: argv.slice(0, end), files, backendArgs };
}

/** A path made absolute against `cwd` as an open passes it on: nothing folded. */
const absolute = (p, cwd) => (p.startsWith("/") ? p : `${cwd.endsWith("/") ? cwd : `${cwd}/`}${p}`);

/** A start's arguments with what names a place made absolute against `cwd`, the folder the
 *  person started from, nothing folded (a `..` after a link is the system's to follow, as the
 *  first process's change of folder follows it): each `--open` path, each after `--files`, and
 *  `--app`'s folder. The start changes folder to `--app`'s, and an app that runs
 *  without a window starts itself again (launch.mjs, keptArenas): that second process is handed
 *  these, so that it opens what the first was asked to. Call it after openPaths has checked them. */
export function absoluteStart(argv, cwd) {
  const { items, end, files } = readArgs(argv);
  const out = [...argv];
  for (const { name, value, at } of items) {
    if ((name !== "--open" && name !== "--app") || value === undefined) continue;
    if (name === "--app") appFolder(value, cwd);
    out[at + 1] = absolute(value, cwd);
  }
  files.forEach((p, i) => (out[end + 1 + i] = absolute(p, cwd)));
  return out;
}

/** `--app`'s folder, refused by the rule a path is (openPaths): one that holds U+FFFD may be
 *  another folder than the one meant, and so may a relative one from a folder whose name does. */
function appFolder(v, cwd) {
  if (v.includes(REPLACEMENT)) {
    throw new Error(`--app: the folder's name holds U+FFFD, which stands for bytes of the command line that are not UTF-8, so it may be another folder than the one meant: give the app's folder by a name that is text`);
  }
  if (absolute(v, cwd).includes(REPLACEMENT)) {
    throw new Error(`--app ${v}: the name of the folder this start was made in may not be text (it reads with U+FFFD, which stands for bytes that are not UTF-8), so it cannot be told from another folder: give the app's folder in full`);
  }
}

/** The paths the `--open` flags of `own` (the start's own flags) and then `files` (after
 *  `--files`) name, made absolute against `cwd`. Throws, naming the flag, on one that names no
 *  path. */
export function openPaths(own, cwd, files = []) {
  const named = [];
  for (const { name, value } of readArgs(own).items) {
    if (name !== "--open") continue;
    if (value === undefined) throw new Error("--open needs a path after it");
    named.push(["--open", value]);
  }
  for (const p of files) named.push(["--files", p]);
  return named.map(([flag, p]) => {
    if (p === "") throw new Error(`${flag} "": an empty path names nothing`);
    // After --open, a path that begins with -- is more likely a flag; after --files every
    // argument is a path, by its contract.
    if (flag === "--open" && p.startsWith("--")) throw new Error(`${flag} ${p}: a flag, not a path; for a name that begins with --, write ./${p}`);
    if (p.includes(REPLACEMENT)) {
      throw new Error(`${flag}: the path holds U+FFFD, which stands for bytes of the command line that are not UTF-8, so it may not be the name on disk: open it from Files, or by its file: URI`);
    }
    // Node gives the current folder's name decoded the same way: a relative path from a folder
    // whose name is not UTF-8 may not name what was meant either. An absolute one is not read
    // against it.
    const full = absolute(p, cwd);
    if (full.includes(REPLACEMENT)) {
      throw new Error(`${flag} ${p}: the name of the folder this start was made in may not be text (it reads with U+FFFD, which stands for bytes that are not UTF-8), so it cannot be told from another folder: give the path in full`);
    }
    return full;
  });
}

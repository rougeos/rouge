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
// - `--uris` is the same for `%U`, the entry of an app that takes links: what reads as an address
//   (a scheme and a colon: a link, a `file:` URI) is passed on as written, anything else is a path.
//   The native module tells which an address is.
// - An absolute path is taken as written, a slash at its end kept.
// - A relative one is the folder the start was made in, a `/`, and the path as written.
// - The argument after an option that takes a value (VALUE_OPTIONS) is its value, never read as
//   an option: `--app --open` is the folder `--open`.
// - `--open` with no path after it, an empty path, and a path after `--open` that begins with
//   `--` (a flag taken for a path) are refused, each with its own line. After `--files` a name
//   that begins with `--` is a path like any other.
// - A name that is not UTF-8 is a path like any other, and is passed on as its bytes (T663). Node
//   decodes the command line, and the current folder's name, with U+FFFD where a byte does not
//   decode: a path that holds one, or a relative one from a folder whose name does, is read again
//   from the system as bytes (startBytes). It is a string when they are UTF-8 (the rare real U+FFFD
//   in a name), a Buffer when they are not, and refused where they cannot be read: it may not be
//   the name on disk. `--app`'s folder is refused in both cases, because Node changes folder by a
//   name that is text alone.
//
// What kinds the app opens, and whether each path is one, the native module checks next, with the
// rules an open on the bus is checked by (kit_core::opens).

import { isUtf8 } from "node:buffer";
import { readFileSync, readlinkSync } from "node:fs";

const REPLACEMENT = "\uFFFD";

/** The options of kit-react's commands that take a value. The argument after one is its value,
 *  whatever it looks like, never an option of its own (`--bundle --new-instance` names a bundle,
 *  and starts no instance of its own). Every reader of a command line goes through this table
 *  (readArgs): the split at `--files` and `--`, the paths, the app's folder, and
 *  cli.mjs's `opt` and `flag`. */
export const VALUE_OPTIONS = new Set(["--app", "--bundle", "--size", "--title-bar", "--open", "--entry", "--css", "--out", "--id", "--name", "--installed", "--launcher", "--order", "--framework", "--arch", "--helper", "--helper-licenses"]);

/** A command's arguments read with VALUE_OPTIONS: its own, in order, each with its index `at`
 *  (`{ name, value }` for an option that takes a value, the value undefined when the line ends
 *  first; `{ name }` for a flag; `{ value }` for any other argument); where its own end (`end`,
 *  at `--files` or `--`); the paths after `--files`, every argument there, a `--` too; and the
 *  backend's flags after `--`. */
export function readArgs(argv) {
  const items = [];
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--files" || a === "--uris") return { items, end: i, files: argv.slice(i + 1), areUris: a === "--uris", backendArgs: [] };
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

/** Refuses `--app`'s folder by the rule a path is refused by (openPaths): one that holds U+FFFD may
 *  be another folder than the one meant, and so may a relative one from a folder whose name does. */
export function checkAppFolder(own, cwd) {
  const v = readArgs(own).items.find(({ name }) => name === "--app")?.value;
  if (v === undefined) return;
  if (v.includes(REPLACEMENT)) {
    throw new Error(`--app: the folder's name holds U+FFFD, which stands for bytes of the command line that are not UTF-8, so it may be another folder than the one meant: give the app's folder by a name that is text`);
  }
  if (absolute(v, cwd).includes(REPLACEMENT)) {
    throw new Error(`--app ${v}: the name of the folder this start was made in may not be text (it reads with U+FFFD, which stands for bytes that are not UTF-8), so it cannot be told from another folder: give the app's folder in full`);
  }
}

/** What Linux keeps of this process's start as bytes: its last arguments, those `argv` was decoded
 *  from, and the folder it was made in. Undefined where that cannot be read, or is not what `argv`
 *  says (macOS, whose names are always UTF-8). */
export function startBytes(argv) {
  try {
    const line = readFileSync("/proc/self/cmdline");
    const all = [];
    for (let at = 0, end; (end = line.indexOf(0, at)) >= 0; at = end + 1) all.push(line.subarray(at, end));
    const args = all.slice(all.length - argv.length);
    if (args.length !== argv.length || args.some((arg, i) => arg.toString() !== argv[i])) return undefined;
    return { args, cwd: readlinkSync("/proc/self/cwd", { encoding: "buffer" }) };
  } catch {
    return undefined;
  }
}

/** The paths the `--open` flags of `own` (the start's own flags) and then `files` (after
 *  `--files`, or with `areUris` after `--uris`, where an address stays as written) name, made
 *  absolute against `cwd`: each a string, or a Buffer when it is not UTF-8.
 *  `bytes`: the start's (startBytes), asked for only when a name may not be text. Throws, naming the
 *  flag, on one that names no path. */
export function openPaths(own, cwd, files = [], bytes = () => undefined, areUris = false) {
  const named = [];
  for (const { name, value, at } of readArgs(own).items) {
    if (name !== "--open") continue;
    if (value === undefined) throw new Error("--open needs a path after it");
    named.push(["--open", value, at + 1]);
  }
  files.forEach((p, i) => named.push([areUris ? "--uris" : "--files", p, own.length + 1 + i]));
  let read;
  return named.map(([flag, p, at]) => {
    if (p === "") throw new Error(`${flag} "": an empty path names nothing`);
    // After --open, a path that begins with -- is more likely a flag; after --files every
    // argument is a path, by its contract.
    if (flag === "--open" && p.startsWith("--")) throw new Error(`${flag} ${p}: a flag, not a path; for a name that begins with --, write ./${p}`);
    if (flag === "--uris" && /^[a-z][a-z0-9+.-]*:/i.test(p)) {
      if (p.includes(REPLACEMENT)) throw new Error(`${flag}: the address holds bytes that are not UTF-8, or U+FFFD: write them as %XX`);
      return p;
    }
    // An absolute path is not read against the current folder, whatever that one's name.
    const full = absolute(p, cwd);
    if (!full.includes(REPLACEMENT)) return full;
    read ??= bytes();
    if (read) {
      const slash = read.cwd.at(-1) === 47 ? "" : "/";
      const exact = p.startsWith("/") ? read.args[at] : Buffer.concat([read.cwd, Buffer.from(slash), read.args[at]]);
      return isUtf8(exact) ? exact.toString() : Buffer.from(exact);
    }
    if (p.includes(REPLACEMENT)) {
      throw new Error(`${flag}: the path holds U+FFFD, which stands for bytes of the command line that are not UTF-8, so it may not be the name on disk: open it from Files, or by its file: URI`);
    }
    throw new Error(`${flag} ${p}: the name of the folder this start was made in may not be text (it reads with U+FFFD, which stands for bytes that are not UTF-8), so it cannot be told from another folder: give the path in full`);
  });
}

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
// - `--open` with no path after it, an empty path, and one that begins with `--` (a flag taken
//   for a path) are refused, each with its own line.
// - A path holding U+FFFD is refused. An app is given names as text, so a name that is not valid
//   UTF-8 is refused on every route (on the bus, `NotText`), and Node decodes the command line
//   with U+FFFD where a byte does not decode: such a path may stand for a name that is not text,
//   or not be the name on disk at all. That refuses on this route the rare real U+FFFD in a name,
//   which an open on the bus, whose URIs escape every byte, delivers as it is. Node decodes the
//   current folder's name the same way, so a relative path (or `--app` folder) from a folder whose
//   name holds U+FFFD is refused too; an absolute one is taken from there.
//
// What kinds the app opens, and whether each path is one, the native module checks next, with the
// rules an open on the bus is checked by (kit_core::opens).

const REPLACEMENT = "\uFFFD";

/** A start's arguments (after `start`) split: its own flags, the paths after `--files` (none
 *  when it is not given), and the backend's flags after `--`. Every argument after `--files` is a
 *  path, a `--` among them too. */
export function splitStart(argv) {
  const files = argv.indexOf("--files");
  const dd = argv.indexOf("--");
  if (files >= 0 && (dd < 0 || files < dd)) return { own: argv.slice(0, files), files: argv.slice(files + 1), backendArgs: [] };
  return { own: dd >= 0 ? argv.slice(0, dd) : argv, files: [], backendArgs: dd >= 0 ? argv.slice(dd + 1) : [] };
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
  const { own, files } = splitStart(argv);
  const out = [];
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    out.push(a);
    if (i >= own.length) {
      if (a === "--files" && files.length + i + 1 === argv.length) {
        out.push(...files.map((p) => absolute(p, cwd)));
        break;
      }
      continue;
    }
    if ((a === "--open" || a === "--app") && i + 1 < own.length) {
      const v = argv[++i];
      if (a === "--app" && !v.startsWith("/") && cwd.includes(REPLACEMENT)) {
        throw new Error(`--app ${v}: the name of the folder this start was made in may not be text (it reads with U+FFFD, which stands for bytes that are not UTF-8), so it cannot be told from another folder: give the app's folder in full`);
      }
      out.push(absolute(v, cwd));
    }
  }
  return out;
}

/** The paths the `--open` flags of `own` (the start's own flags) and then `files` (after
 *  `--files`) name, made absolute against `cwd`. Throws, naming the flag, on one that names no
 *  path. */
export function openPaths(own, cwd, files = []) {
  const named = [];
  for (let i = 0; i < own.length; i++) {
    if (own[i] !== "--open") continue;
    if (own[i + 1] === undefined) throw new Error("--open needs a path after it");
    named.push(["--open", own[++i]]);
  }
  for (const p of files) named.push(["--files", p]);
  return named.map(([flag, p]) => {
    if (p === "") throw new Error(`${flag} "": an empty path names nothing`);
    if (p.startsWith("--")) throw new Error(`${flag} ${p}: a flag, not a path; for a name that begins with --, write ./${p}`);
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

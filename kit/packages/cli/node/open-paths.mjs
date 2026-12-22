// The paths a start opens, from its command line (`kit-react start --open PATH ...`; T558,
// docs/proposals/opens.md, "kit-react start --open PATH"). They are the paths the session bus
// would carry for the same open: nothing of them is folded here, so that `/a/link/../x` names what
// the file system says it names (the link followed, then `..`), not `/a/x`.
//
// - An absolute path is taken as written, a slash at its end kept.
// - A relative one is the folder the start was made in, a `/`, and the path as written.
// - `--open` with no path after it, an empty path, and one that begins with `--` (a flag taken
//   for a path) are refused, each with its own line.
// - A path holding U+FFFD is refused: Node decodes the command line, and puts U+FFFD where a byte
//   does not decode, so such a path may not be the name on disk. That refuses the rare real U+FFFD
//   in a name, the cost of never opening a mangled one; the bus, whose URIs escape every byte,
//   carries any name.
//
// What kinds the app opens, and whether each path is one, the native module checks next, with the
// rules an open on the bus is checked by (kit_core::opens).

const REPLACEMENT = "\uFFFD";

/** The paths the `--open` flags of `argv` (the start's own arguments, before `--`) name, made
 *  absolute against `cwd`. Throws, naming the flag, on one that names no path. */
export function openPaths(argv, cwd) {
  const out = [];
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] !== "--open") continue;
    const p = argv[i + 1];
    i++;
    if (p === undefined) throw new Error("--open needs a path after it");
    if (p === "") throw new Error('--open "": an empty path names nothing');
    if (p.startsWith("--")) throw new Error(`--open ${p}: a flag, not a path; for a name that begins with --, write ./${p}`);
    if (p.includes(REPLACEMENT)) {
      throw new Error("--open: the path holds U+FFFD, which stands for bytes of the command line that are not UTF-8, so it may not be the name on disk: open it from Files, or by its file: URI");
    }
    out.push(p.startsWith("/") ? p : `${cwd.endsWith("/") ? cwd : `${cwd}/`}${p}`);
  }
  return out;
}

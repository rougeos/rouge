// A folder for the canvas's Unix sockets, short enough for the system whatever the checkout's
// path is (T1943): a socket's path has a limit of its own, counted in bytes, and work folders are
// often longer than that.
import { execFileSync } from "node:child_process";
import { randomBytes } from "node:crypto";
import { mkdirSync, rmSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

/** The most bytes a Unix socket's path may have. */
export const LIMIT = process.platform === "darwin" ? 103 : 107;

const KIT = resolve(fileURLToPath(new URL("../../..", import.meta.url)));

/** The main checkout, which a worktree's path is longer than; undefined outside a git checkout. */
function mainCheckout() {
  try {
    const git = execFileSync("git", ["-C", KIT, "rev-parse", "--path-format=absolute", "--git-common-dir"], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] });
    return dirname(git.trim());
  } catch { return undefined; }
}

/**
 * `folder`, when the path of `longest` (the longest socket name made under it) fits there. Else a
 * new folder of a short random name in the main checkout's build/, for `removeSocketFolder` to
 * remove. An error that names the path and its length when neither fits.
 */
export function socketFolder(folder, longest, { limit = LIMIT, root } = {}) {
  const bytes = (dir) => Buffer.byteLength(join(dir, longest));
  if (bytes(folder) <= limit) return folder;
  const main = root ?? mainCheckout();
  const short = main && join(main, "build", "s", randomBytes(4).toString("hex"));
  if (!short || bytes(short) > limit) {
    const path = join(short ?? folder, longest);
    throw new Error(`the canvas's socket ${path} would have a path of ${Buffer.byteLength(path)} bytes, and the system allows ${limit}: use a checkout or a folder with a shorter path`);
  }
  mkdirSync(short, { recursive: true, mode: 0o700 });
  return short;
}

/** Removes `folder` if `socketFolder` made it (build/s/<8 hex digits>); any other stays. */
export function removeSocketFolder(folder) {
  const s = dirname(folder);
  if (/^[0-9a-f]{8}$/.test(basename(folder)) && basename(s) === "s" && basename(dirname(s)) === "build") rmSync(folder, { recursive: true, force: true });
}

/**
 * The longest socket name in a folder that holds a canvas's work: the renderer's socket beside our
 * inspect one (backend-rune/src/inspect.rs, renderer_socket), and on Linux sway's in `xdg/`.
 */
export const WORK_SOCKET = process.platform === "linux" ? `xdg/sway-ipc.${process.getuid()}.4194304.sock` : "inspect.sock.renderer";

/** The fault a canvas's app printed for its inspect socket at `path` (backend-rune/src/lib.rs), if
 *  its `output` holds it: without the socket a tool would wait for nothing. */
export function inspectFault(output, path) {
  const start = `kit: inspect socket ${path}: `;
  const line = output.split("\n").find((l) => l.startsWith(start));
  return line && `the canvas could not open its inspect socket ${path} (${Buffer.byteLength(path)} bytes): ${line.slice(start.length)}`;
}

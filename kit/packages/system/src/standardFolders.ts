// The person's Documents, Downloads and Projects, read in the app's own process (T660, T689, D407).
// They are lines of a file any toolkit reads, user-dirs.dirs in the settings folder (XDG_CONFIG_HOME):
// XDG_DOCUMENTS_DIR="$HOME/files/Documents". Files alone are read, so no helper is started (D228's
// is for what needs a library or a bus).
//
// What an app gets is a real folder: each path is followed from the root, name by name, links
// included, and counts only where it ends at a directory strictly inside Files ($HOME/files). Each
// directory passed is watched, for the one name taken from it, before that name is looked at: so
// no change falls between the look and the watch, and a change anywhere on the way (the file
// replaced, a folder above renamed, a link turned elsewhere) reads everything again.
//
// - One operation at a time: a disk that does not answer holds one of the process's file threads,
//   never more.
// - The file is the person's, so any program of theirs may write it: it is opened without waiting
//   (a pipe put in its place cannot hold it), must be a regular file, and is read to 64 KB.
// - Changes are read again after 100 ms, the last of a burst included: at most ten reads a second,
//   and none while nothing changes.
//
// On macOS all of a process's folder watches share one stream of the system's, which each watch made
// or ended replaces; a change the old one had held (up to 50 ms) is told to nobody, and measured, 59
// of 60 such were lost. So a watch is kept from read to read, and a read that made or ended one is
// followed by one more, 200 ms later: the system gives no word when a watch counts, and it is that
// second look, not the wait, that makes it right. A watch another part of the process makes or ends
// within 50 ms of a change can still lose it here.
//
// A path on disk is bytes, not text. Inside this file one is held as latin1, a character a byte,
// so that nothing is lost and it can be cut and compared as text.
import type { FSWatcher } from "node:fs";

/** The folder of the account that holds the person's own files, which they see as Files
 *  (`~/files`). Its name is here and nowhere else in TypeScript. */
export const FILES_FOLDER = "files";

/** A folder's path from Files, exactly as on disk: names joined with "/", never empty, with no "/"
 *  at either end and no "." or "..". Text where its bytes are UTF-8, else the bytes themselves,
 *  so that no other folder can be opened in its place. */
export type FolderPath = string | Uint8Array;

/** The person's standard folders. Each is undefined for none: not set, missing, not a directory,
 *  Files itself, or outside Files. */
export interface StandardFolders {
  readonly documents: FolderPath | undefined;
  readonly downloads: FolderPath | undefined;
  readonly projects: FolderPath | undefined;
}

/** What `folders.standard` holds: the three above, and the folders for a kind of file where the
 *  account has set one. Those three are left out, not undefined, where it has none. */
export interface AccountFolders extends StandardFolders {
  readonly pictures?: FolderPath;
  readonly music?: FolderPath;
  readonly videos?: FolderPath;
}

const FILE = "user-dirs.dirs";
const MAX_FILE = 64 * 1024;
/** The system's own limits: a path's length, and the links followed on the way. */
const MAX_PATH = 4096;
const MAX_LINKS = 40;
const PAUSE_MS = 100;
/** macOS: how long after a read that made or ended a watch the next one comes. */
const AGAIN_MS = 200;

interface Watched {
  readonly watcher: FSWatcher;
  /** The names looked at in this directory by the latest read. */
  names: Set<string>;
  /** It failed and was closed: the next read makes another. */
  isEnded: boolean;
}

const bytesOf = (path: string) => Buffer.from(path, "latin1");
const heldAs = (text: string) => Buffer.from(text).toString("latin1");

/** The paths the file gives, by variable: the last line of each that is one. A value is quoted,
 *  a backslash before a character that is itself, and starts with $HOME or is absolute. */
export function readUserDirs(file: string, home: string): Map<string, string> {
  const paths = new Map<string, string>();
  for (const line of file.split("\n")) {
    const [, name, value] = /^\s*(XDG_\w+_DIR)\s*=\s*"((?:[^"\\]|\\.)*)"/.exec(line) ?? [];
    if (name === undefined || !/^(\$HOME(\/|$)|\/)/.test(value)) continue;
    const path = (value.startsWith("$HOME") ? home : "") + value.replace(/^\$HOME/, "").replace(/\\(.)/g, "$1");
    if (path.length <= MAX_PATH && !path.includes("\0")) paths.set(name, path);
  }
  return paths;
}

/** Calls `onValue` with the folders once they are read, then each time one of them changes, until
 *  the returned function is called. */
export function observeStandardFolders(onValue: (value: AccountFolders) => void): () => void {
  const { constants, watch } = process.getBuiltinModule("node:fs");
  const { lstat, open, readlink } = process.getBuiltinModule("node:fs/promises");
  const { homedir } = process.getBuiltinModule("node:os");
  const { isUtf8 } = process.getBuiltinModule("node:buffer");

  /** macOS: watches are kept (see the head of this file). The stream there is by path, so a kept
   *  one still covers a folder replaced by another of its name. */
  const isKept = process.platform === "darwin";
  /** By directory. */
  let watched = new Map<string, Watched>();
  let timer: ReturnType<typeof setTimeout> | undefined;
  let isReading = false;
  /** A change came during the read: what it read may be old. */
  let isDirty = false;
  let isOver = false;
  let last: string | undefined;

  const onChange = () => {
    if (isOver) return;
    if (isReading) isDirty = true;
    else timer ??= setTimeout(read, PAUSE_MS);
  };

  const read = async () => {
    timer = undefined;
    isReading = true;
    isDirty = false;
    // A directory may have been replaced by another of its name since the last read, so each read
    // watches anew, and the old watches end after it. A kept watch moves over instead.
    const before = watched;
    watched = new Map();
    let hasNewWatch = false;
    const observe = (directory: string, name: string) => {
      const mine = watched.get(directory);
      if (mine !== undefined) return void mine.names.add(name);
      if (isOver) return;
      const kept = isKept ? before.get(directory) : undefined;
      if (kept !== undefined && !kept.isEnded) {
        before.delete(directory);
        kept.names = new Set([name]);
        return void watched.set(directory, kept);
      }
      try {
        const watcher = watch(bytesOf(directory), { persistent: false, encoding: "latin1" }, (_, changed) => {
          if (changed === null || entry.names.has(changed)) onChange();
        });
        const entry: Watched = { watcher, names: new Set([name]), isEnded: false };
        watcher.on("error", () => {
          entry.isEnded = true;
          watcher.close();
        });
        watched.set(directory, entry);
        hasNewWatch = true;
      } catch {
        // No right to read it, or no watch left: what is there now is still read.
      }
    };

    /** The names of the place `path` leads to, from the root, every link followed. Throws where
     *  there is none. */
    const follow = async (path: string): Promise<readonly string[]> => {
      const real: string[] = [];
      const names = path.split("/").reverse();
      let links = 0;
      // Only a folder is watched: a watch on a file, kept, would stay on it after it is replaced.
      let isFolder = true;
      while (names.length > 0) {
        const name = names.pop()!;
        if (name === "" || name === ".") continue;
        if (name === "..") {
          isFolder = true;
          real.pop();
          continue;
        }
        if (!isFolder) throw new Error("not a folder");
        const directory = `/${real.join("/")}`;
        observe(directory, name);
        real.push(name);
        const at = bytesOf(`/${real.join("/")}`);
        const found = await lstat(at);
        if (!found.isSymbolicLink()) {
          isFolder = found.isDirectory();
          continue;
        }
        if (++links > MAX_LINKS) throw new Error("too many links");
        const target = await readlink(at, "latin1");
        real.pop();
        if (target.startsWith("/")) real.length = 0;
        names.push(...target.split("/").reverse());
      }
      return real;
    };

    const readFile = async (path: string): Promise<string> => {
      const file = await open(bytesOf(path), constants.O_RDONLY | constants.O_NONBLOCK);
      try {
        if (!(await file.stat()).isFile()) return "";
        const buffer = Buffer.alloc(MAX_FILE);
        let length = 0;
        while (length < MAX_FILE) {
          const { bytesRead } = await file.read(buffer, length, MAX_FILE - length, length);
          if (bytesRead === 0) break;
          length += bytesRead;
        }
        return buffer.toString("latin1", 0, length);
      } finally {
        await file.close();
      }
    };

    /** `path`'s real place from Files, or undefined where that is not a directory inside it. */
    const inFiles = async (path: string | undefined, files: readonly string[]): Promise<string | undefined> => {
      if (path === undefined) return undefined;
      try {
        const real = await follow(path);
        const isInside = real.length > files.length && files.every((name, i) => real[i] === name);
        return isInside && (await lstat(bytesOf(`/${real.join("/")}`))).isDirectory() ? real.slice(files.length).join("/") : undefined;
      } catch {
        return undefined;
      }
    };

    let documents: string | undefined;
    let downloads: string | undefined;
    let projects: string | undefined;
    let pictures: string | undefined;
    let music: string | undefined;
    let videos: string | undefined;
    try {
      const account = heldAs(homedir());
      const set = process.env.XDG_CONFIG_HOME;
      const settings = set?.startsWith("/") ? heldAs(set) : `${account}/.config`;
      const paths = readUserDirs(await readFile(`/${(await follow(`${settings}/${FILE}`)).join("/")}`), account);
      const files = await follow(`${account}/${FILES_FOLDER}`);
      documents = await inFiles(paths.get("XDG_DOCUMENTS_DIR"), files);
      downloads = await inFiles(paths.get("XDG_DOWNLOAD_DIR"), files);
      projects = await inFiles(paths.get("XDG_PROJECTS_DIR"), files);
      pictures = await inFiles(paths.get("XDG_PICTURES_DIR"), files);
      music = await inFiles(paths.get("XDG_MUSIC_DIR"), files);
      videos = await inFiles(paths.get("XDG_VIDEOS_DIR"), files);
    } catch {
      // No file, or none that can be read, or no Files: no folder is set.
    }

    // What is left is not looked at any more (all of them, where none is kept).
    let hasEndedWatch = false;
    for (const { watcher, isEnded } of before.values()) {
      if (!isEnded) hasEndedWatch = true;
      watcher.close();
    }
    isReading = false;
    if (isOver) {
      for (const { watcher } of watched.values()) watcher.close();
      return;
    }
    if (isKept && (hasNewWatch || hasEndedWatch)) {
      // Also the read of any change told meanwhile: onChange sets no second timer.
      timer = setTimeout(read, AGAIN_MS);
    }
    if (isDirty) onChange();
    const now = JSON.stringify([documents, downloads, projects, pictures, music, videos]);
    if (now === last) return;
    last = now;
    const given = (path: string | undefined): FolderPath | undefined => {
      if (path === undefined) return undefined;
      const bytes = bytesOf(path);
      return isUtf8(bytes) ? bytes.toString() : Uint8Array.from(bytes);
    };
    const more: Record<string, FolderPath> = {};
    for (const [kind, path] of Object.entries({ pictures, music, videos })) {
      if (path !== undefined) more[kind] = given(path)!;
    }
    onValue({ documents: given(documents), downloads: given(downloads), projects: given(projects), ...more });
  };

  void read();
  return () => {
    isOver = true;
    clearTimeout(timer);
    for (const { watcher } of watched.values()) watcher.close();
  };
}

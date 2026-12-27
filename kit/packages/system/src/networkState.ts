// How the computer's networks are, as the network service writes it for everybody (T898,
// os/services/network): /run/rouge/network/state.json, replaced whole at each change. Read in the
// app's own process, so no helper is started. Its names are those of the interface file there.
//
// No folder is `noService`: there is no network service here. A folder without a file that is
// understood is `unknown`, which is never "there is no network". Every folder on the way is watched
// for the one name taken from it, before that name is looked at, so no change falls between the look
// and the watch, and the folder may go and come. Nothing polls.
//
// The file says which networks are near the computer: nothing of it is ever written to a log.
import type { FSWatcher } from "node:fs";
import { countOf, fieldsOf, textOf, truthOf, type Fields } from "./serviceRead.ts";

/** A network's name: 1 to 32 bytes, which need not be text. */
export interface NetworkName {
  /** To show, as plain text. Two networks can look the same. */
  readonly text: string;
  /** The name itself, in base64: compare and send this one. */
  readonly bytes: string;
}

/** `other`: this computer cannot join it. */
export type NetworkSecurity = "open" | "password" | "enterprise" | "other";

export type NetworkBars = 1 | 2 | 3;

/** The network the computer is on. It has an address, which says nothing of the internet. */
export interface JoinedNetwork {
  readonly name: NetworkName;
  readonly security: NetworkSecurity;
  readonly bars: NetworkBars;
  /** Of a saved one: what stays with it until it is forgotten. */
  readonly savedId: string | undefined;
}

export interface JoiningNetwork {
  readonly name: NetworkName;
  readonly security: NetworkSecurity;
  readonly savedId: string | undefined;
  /** False: the computer does it by itself. */
  readonly isAsked: boolean;
}

export interface WifiState {
  readonly isOn: boolean;
  /** Something else holds the radio off, and it cannot be turned on from here. */
  readonly heldOffBy: "switch" | "other" | undefined;
  /** Both can be there for a moment. */
  readonly joined: JoinedNetwork | undefined;
  readonly joining: JoiningNetwork | undefined;
}

/** `unknown`: joined, and nobody has checked further, which is drawn as an ordinary connection. */
export type Internet = "offline" | "unknown" | "signIn" | "noInternet" | "online";

export type CableState = "none" | "unplugged" | "joining" | "joined" | "notKnown";

export interface NetworkState {
  /** Of the whole computer, by cable or Wi-Fi. */
  readonly internet: Internet;
  /** With `signIn`: the page to open, in the sign-in window alone. */
  readonly signInPage: string | undefined;
  /** False: a network saved now is forgotten at the next start. */
  readonly isKept: boolean;
  /** Data costs money or is counted. Undefined: not known. */
  readonly isMetered: boolean | undefined;
  /** Another number than before: the saved networks have changed. */
  readonly savedRevision: number;
  readonly cable: CableState;
  /** Undefined: this computer has no Wi-Fi device now. */
  readonly wifi: WifiState | undefined;
}

const VERSION = 1;
/** The file holds two networks at most, under 1 KiB. */
const MAX_FILE = 64 * 1024;
/** After a change, before the file is read: the rest of a burst is read with it. */
const PAUSE_MS = 50;
/** macOS: how long after a read that made a watch the next one comes (standardFolders.ts). */
const AGAIN_MS = 200;

const SECURITIES: readonly NetworkSecurity[] = ["open", "password", "enterprise", "other"];
const CABLES: readonly CableState[] = ["none", "unplugged", "joining", "joined"];
const INTERNET: Readonly<Record<string, Internet>> = {
  offline: "offline", unknown: "unknown", sign_in: "signIn", no_internet: "noInternet", online: "online",
};

const optional = <T>(v: unknown, read: (v: unknown) => T): T | undefined => (v === undefined ? undefined : read(v));

export function readName(v: unknown): NetworkName {
  const o = fieldsOf(v);
  return { text: textOf(o.text), bytes: textOf(o.bytes) };
}

/** A kind that is not known here is one that cannot be joined here. */
export function readSecurity(v: unknown): NetworkSecurity {
  const word = textOf(v);
  return SECURITIES.find((s) => s === word) ?? "other";
}

export function readBars(v: unknown): NetworkBars {
  return Math.min(3, Math.max(1, countOf(v))) as NetworkBars;
}

function readJoined(v: unknown): JoinedNetwork {
  const o = fieldsOf(v);
  return { name: readName(o.name), security: readSecurity(o.security), bars: readBars(o.bars), savedId: optional(o.network, textOf) };
}

function readJoining(v: unknown): JoiningNetwork {
  const o = fieldsOf(v);
  return { name: readName(o.name), security: readSecurity(o.security), savedId: optional(o.network, textOf), isAsked: truthOf(o.asked) };
}

function readWifi(v: unknown): WifiState {
  const o = fieldsOf(v);
  return {
    isOn: truthOf(o.on),
    heldOffBy: optional(o.held_off_by, (by) => (textOf(by) === "switch" ? "switch" : "other")),
    joined: optional(o.joined, readJoined),
    joining: optional(o.joining, readJoining),
  };
}

/** The file's text as a state. It throws at what is not one, a version not known here included. */
export function readNetworkState(text: string): NetworkState {
  const o: Fields = fieldsOf(JSON.parse(text));
  if (o.version !== VERSION) throw new Error("another version");
  const internet = textOf(o.internet);
  const cable = textOf(o.cable);
  return {
    internet: Object.hasOwn(INTERNET, internet) ? INTERNET[internet] : "unknown",
    signInPage: optional(o.sign_in_page, textOf),
    isKept: truthOf(o.kept),
    isMetered: optional(o.metered, truthOf),
    savedRevision: countOf(o.saved),
    cable: CABLES.find((c) => c === cable) ?? "notKnown",
    wifi: optional(o.wifi, readWifi),
  };
}

export interface FollowedState {
  readonly end: () => void;
  /** Resolves once a reading that began after this call has been told, or at the end. */
  readonly refresh: () => Promise<void>;
}

interface Watched {
  readonly watcher: FSWatcher;
  /** The name looked for in this folder. */
  readonly name: string;
}

/** Calls `onValue` with the state once it is read, and with each new one. */
export function followNetworkState(
  file: string, onValue: (value: NetworkState) => void, onNoService: () => void, onUnknown: () => void,
): FollowedState {
  const { constants, watch } = process.getBuiltinModule("node:fs");
  const { open, stat } = process.getBuiltinModule("node:fs/promises");
  const { dirname, join, parse, relative, sep } = process.getBuiltinModule("node:path");

  const { root } = parse(file);
  const names = relative(root, file).split(sep);
  /** By folder. */
  const watched = new Map<string, Watched>();
  let timer: ReturnType<typeof setTimeout> | undefined;
  let isReading = false;
  /** A change came during the read: what it read may be old. */
  let isDirty = false;
  let isOver = false;
  let hasNewWatch = false;
  let last: string | undefined;
  let waiting: (() => void)[] = [];

  const drop = (folder: string) => {
    watched.get(folder)?.watcher.close();
    watched.delete(folder);
  };

  const onChange = () => {
    if (isOver) return;
    if (isReading) isDirty = true;
    else timer ??= setTimeout(read, PAUSE_MS);
  };

  const observe = (folder: string, name: string) => {
    if (isOver || watched.has(folder)) return;
    try {
      const watcher = watch(folder, { persistent: false }, (_, changed) => {
        if (changed !== null && changed !== name) return;
        // What was watched under that name may be another folder now.
        for (const under of [...watched.keys()]) {
          if (under === join(folder, name) || under.startsWith(join(folder, name) + sep)) drop(under);
        }
        onChange();
      });
      watcher.on("error", () => {
        drop(folder);
        onChange();
      });
      watched.set(folder, { watcher, name });
      hasNewWatch = true;
    } catch {
      // Not there, or no right to watch it: what is there now is still read.
    }
  };

  /** The file's text, or why there is none: `noFolder` where the service's folder is not there. */
  const look = async (): Promise<{ readonly text: string } | "noFolder" | "noFile"> => {
    let folder = root;
    for (const name of names.slice(0, -1)) {
      observe(folder, name);
      folder = join(folder, name);
      try {
        if (!(await stat(folder)).isDirectory()) return "noFolder";
      } catch (error) {
        return (error as NodeJS.ErrnoException).code === "EACCES" ? "noFile" : "noFolder";
      }
    }
    observe(dirname(file), names.at(-1)!);
    try {
      const handle = await open(file, constants.O_RDONLY | constants.O_NONBLOCK);
      try {
        if (!(await handle.stat()).isFile()) return "noFile";
        const buffer = Buffer.alloc(MAX_FILE + 1);
        let length = 0;
        while (length < buffer.length) {
          const { bytesRead } = await handle.read(buffer, length, buffer.length - length, length);
          if (bytesRead === 0) break;
          length += bytesRead;
        }
        return length > MAX_FILE ? "noFile" : { text: buffer.toString("utf8", 0, length) };
      } finally {
        await handle.close();
      }
    } catch {
      return "noFile";
    }
  };

  const read = async () => {
    clearTimeout(timer);
    timer = undefined;
    isReading = true;
    isDirty = false;
    hasNewWatch = false;
    const asked = waiting;
    waiting = [];
    const found = await look();
    // The end came during the reading: those who wait for this one are not on `waiting` any more.
    if (isOver) {
      for (const resolve of asked) resolve();
      return;
    }
    let value: NetworkState | undefined;
    if (typeof found === "object") {
      try {
        value = readNetworkState(found.text);
      } catch {
        // Not known: nothing of the file is said anywhere.
      }
    }
    const told = found === "noFolder" ? "noFolder" : value === undefined ? "notKnown" : JSON.stringify(value);
    if (told !== last) {
      last = told;
      if (found === "noFolder") onNoService();
      else if (value === undefined) onUnknown();
      else onValue(value);
    }
    isReading = false;
    for (const resolve of asked) resolve();
    if (isOver) return;
    // Somebody waits for a reading that begins after their call, which this one did not.
    if (waiting.length > 0) void read();
    else if (isDirty) timer = setTimeout(read, PAUSE_MS);
    else if (hasNewWatch && process.platform === "darwin") timer = setTimeout(read, AGAIN_MS);
  };

  void read();
  return {
    end: () => {
      isOver = true;
      clearTimeout(timer);
      for (const folder of [...watched.keys()]) drop(folder);
      for (const resolve of waiting) resolve();
      waiting = [];
    },
    refresh: () => new Promise<void>((resolve) => {
      if (isOver) return resolve();
      waiting.push(resolve);
      if (!isReading) void read();
    }),
  };
}

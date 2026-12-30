// How the computer's networks are, as the network service writes it for everybody (T898,
// os/services/network): /run/rouge/network/state.json, replaced whole at each change. Read in the
// app's own process, so no helper is started. Its names are those of the interface file there.
//
// Followed as stateFile.ts says. A file that is not understood is `unknown`, which is never "there is
// no network".
//
// The file says which networks are near the computer: nothing of it is ever written to a log.
import { countOf, fieldsOf, listOf, textOf, truthOf, type Fields } from "./serviceRead.ts";
import { followStateFile, readStateOnce, type FollowedState, type StateFile, type StateReading } from "./stateFile.ts";

export type { FollowedState };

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
  /** The addresses the computer has on it now, as plain text: IPv4 first, then IPv6, and none that works on
   *  this network's own link alone. Empty for a moment while there is none, and with an older service. They
   *  say where the computer is: show them, never log them. */
  readonly addresses: readonly string[];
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

/** `joining` can stay for good, where something is at the other end and nobody gives out addresses: never drawn
 *  as a wait that ends. */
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
  return {
    name: readName(o.name), security: readSecurity(o.security), bars: readBars(o.bars), savedId: optional(o.network, textOf),
    addresses: optional(o.addresses, (addresses) => listOf(addresses, textOf)) ?? [],
  };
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
    signInPage: optional(o.sign_in_open, textOf),
    isKept: truthOf(o.kept),
    isMetered: optional(o.metered, truthOf),
    savedRevision: countOf(o.saved),
    cable: CABLES.find((c) => c === cable) ?? "notKnown",
    wifi: optional(o.wifi, readWifi),
  };
}

/** How the computer is connected, for a screen that anybody can read: never to which network. */
export type NetworkConnection =
  | { readonly kind: "cable" }
  | { readonly kind: "wifi"; readonly bars: NetworkBars }
  | { readonly kind: "none" }
  /** Turned off, or held off by something else. */
  | { readonly kind: "wifiOff" }
  /** No Wi-Fi device, and nothing on a cable. */
  | { readonly kind: "noDevice" };

export function connectionOf({ cable, wifi }: NetworkState): NetworkConnection {
  if (cable === "joined") return { kind: "cable" };
  if (wifi === undefined) return { kind: "noDevice" };
  if (!wifi.isOn || wifi.heldOffBy !== undefined) return { kind: "wifiOff" };
  return wifi.joined ? { kind: "wifi", bars: wifi.joined.bars } : { kind: "none" };
}

/** The computer is on no network, by cable or Wi-Fi, and on its way to none by Wi-Fi. */
export const isUnconnected = ({ cable, wifi }: NetworkState): boolean =>
  cable !== "joined" && wifi?.joined === undefined && wifi?.joining === undefined;

const stateFile = <T>(file: string, of: (state: NetworkState) => T): StateFile<T> => ({ file, maxBytes: MAX_FILE, read: (text) => of(readNetworkState(text)) });

/** Calls `onValue` with what `of` takes from the state once it is read, and with each new one. Nothing else of the
 *  file is kept. */
export function followNetworkState<T>(
  file: string, of: (state: NetworkState) => T, onValue: (value: T) => void, onNoService: () => void, onUnknown: () => void,
): FollowedState {
  return followStateFile(stateFile(file, of), onValue, onNoService, onUnknown);
}

/** The state as the file says it now. */
export const readNetworkStateOnce = (file: string): Promise<StateReading<NetworkState>> => readStateOnce(stateFile(file, (state) => state));

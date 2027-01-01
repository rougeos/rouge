// What the Wi-Fi item of the bar and the Wi-Fi tile show of the network service's state, and the rows
// of their menu (T1897). No words here.
import type { JoinedNetwork, NetworkBars, NetworkName, NetworkState, SeenNetwork, SystemValue } from "@rouge-kit/system";

/** At most this many networks in the menu. */
const MAX_ROWS = 15;

type ShownInternet = "usual" | "none" | "signIn";

/** The cable the computer is connected by, whatever Wi-Fi does beside it. */
export interface WifiCable {
  readonly internet: ShownInternet;
}

export type WifiShown =
  /** No item and no tile: no service, no Wi-Fi device, or nothing read yet. */
  | { readonly kind: "absent" }
  /** It was there, and is not known now. */
  | { readonly kind: "unknown" }
  /** A cable is in use, and Wi-Fi is not. */
  | { readonly kind: "cable" }
  | { readonly kind: "heldOff" }
  | { readonly kind: "off" }
  | { readonly kind: "notJoined" }
  | { readonly kind: "joining"; readonly name: string }
  | { readonly kind: "joined"; readonly name: string; readonly bars: NetworkBars; readonly internet: ShownInternet };

const shownInternet = (internet: NetworkState["internet"]): ShownInternet =>
  internet === "noInternet" ? "none" : internet === "signIn" ? "signIn" : "usual";

export function wifiCable(read: SystemValue<NetworkState>): WifiCable | undefined {
  return read.kind === "value" && read.value.cable === "joined" ? { internet: shownInternet(read.value.internet) } : undefined;
}

/** A switch in the computer's own hardware, or something else, holds Wi-Fi off: also beside a cable,
 *  which is what is shown then. */
export const isWifiHeldOff = (read: SystemValue<NetworkState>): boolean =>
  read.kind === "value" && read.value.wifi?.heldOffBy !== undefined;

export function wifiShown(read: SystemValue<NetworkState>, wasThere: boolean): WifiShown {
  if (read.kind === "unknown") return wasThere ? { kind: "unknown" } : { kind: "absent" };
  if (read.kind === "noService" || read.value.wifi === undefined) return { kind: "absent" };
  const { cable, internet, wifi } = read.value;
  if (cable === "joined" && wifi.joined === undefined && wifi.joining === undefined) return { kind: "cable" };
  if (wifi.heldOffBy !== undefined) return { kind: "heldOff" };
  if (!wifi.isOn) return { kind: "off" };
  if (wifi.joined) {
    const { name, bars } = wifi.joined;
    return { kind: "joined", name: name.text, bars, internet: shownInternet(internet) };
  }
  return wifi.joining ? { kind: "joining", name: wifi.joining.name.text } : { kind: "notJoined" };
}

/** Whether the computer is to look around: only for an open menu, with Wi-Fi on. Each time this turns
 *  true it asks once, so a look that ended because Wi-Fi went, or the service, starts again when it is
 *  back, and never by itself otherwise. */
export function looksAround(read: SystemValue<NetworkState>, isMenuOpen: boolean): boolean {
  const wifi = read.kind === "value" ? read.value.wifi : undefined;
  return isMenuOpen && wifi !== undefined && wifi.isOn && wifi.heldOffBy === undefined;
}

export interface WifiRow {
  /** The name's bytes and the kind of security, which make a network. Never drawn or written down. */
  readonly key: string;
  readonly name: NetworkName;
  readonly security: SeenNetwork["security"];
  readonly bars: NetworkBars;
  readonly savedId: string | undefined;
  readonly hasWrongPassword: boolean;
  readonly isJoined: boolean;
  /** It was listed since the menu opened, and is not near any more. */
  readonly isGone: boolean;
}

/** Whether a press asks for its password first: one that is not saved, or whose saved one did not work. */
export const needsPassword = (row: WifiRow): boolean =>
  !row.isGone && row.security === "password" && (row.savedId === undefined || row.hasWrongPassword);

/** Whether a press can join it, or asks for what it takes to. */
export const canJoin = (row: WifiRow): boolean =>
  needsPassword(row) || (!row.isGone && !row.hasWrongPassword && (row.savedId !== undefined || row.security === "open"));

const keyOf = (network: { readonly name: NetworkName; readonly security: string }) => `${network.security}:${network.name.bytes}`;

const rank = (row: WifiRow) => (row.isJoined ? 0 : row.savedId !== undefined ? 1 : 2);

/** The rows after `shown`, those of the menu as it is open: none for one that opens. No row moves
 *  under the pointer: what is new comes at the end, and what is gone stays. A menu that opens has the
 *  joined one first, then the saved ones, then the others, each by strength. The joined one always has a row:
 *  in a full menu the last is its. */
export function wifiRows(shown: readonly WifiRow[], seen: readonly SeenNetwork[], joined: JoinedNetwork | undefined): readonly WifiRow[] {
  const found = new Map<string, WifiRow>();
  for (const network of seen) {
    found.set(keyOf(network), { ...network, key: keyOf(network), isJoined: false, isGone: false });
  }
  if (joined) {
    const key = keyOf(joined);
    const row = found.get(key);
    found.set(key, { hasWrongPassword: false, ...row, ...joined, key, isJoined: true, isGone: false });
  }
  const kept = shown.map((row) => found.get(row.key) ?? { ...row, isJoined: false, isGone: true });
  const listed = new Set(shown.map((row) => row.key));
  const added = [...found.values()].filter((row) => !listed.has(row.key)).sort((a, b) => rank(a) - rank(b) || b.bars - a.bars);
  const rows = [...kept, ...added];
  const joinedAt = rows.findIndex((row) => row.isJoined);
  return joinedAt < MAX_ROWS ? rows.slice(0, MAX_ROWS) : [...rows.slice(0, MAX_ROWS - 1), rows[joinedAt]!];
}

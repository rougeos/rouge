// What the Bluetooth service says (T2252, os/services/bluetooth/com.rougeos.Bluetooth.varlink): its
// state file, and the answers of `Watch` and `Add`, each value checked, its words in this package's
// names. What is not understood is `unknown`, which is never "there is no Bluetooth" or "there are no
// devices".
//
// A device's name is a stranger's text: it is in no log line and no error, and printing a value does
// not show it. No address is ever here.
import { countOf, fieldsOf, listOf, textOf, truthOf, type Fields } from "./serviceRead.ts";
import { wordOf } from "./serviceEnd.ts";

/** What whoever made or named a device wrote: only to show, through `deviceName`. */
export class BluetoothName {
  readonly text: string;

  constructor(text: string) {
    this.text = text;
  }

  [Symbol.for("nodejs.util.inspect.custom")](): string {
    return "BluetoothName(…)";
  }
}

export type DeviceKind = "keyboard" | "mouse" | "headphones" | "speaker" | "gamepad" | "phone" | "computer" | "other";

/** What the bar's icon needs: from the file that every program may read. */
export interface BluetoothState {
  /** False: this computer has no adapter now. Show no menu item. */
  readonly hasAdapter: boolean;
  /** False also where there is no adapter. */
  readonly isOn: boolean;
}

/** `onForKeyboard`: on although it was switched off before, as the computer would have had no
 *  keyboard. `offBySwitch`: a switch or a key holds it off, and it cannot be switched on from here. */
export type BluetoothPower = "on" | "onForKeyboard" | "off" | "offBySwitch" | "noAdapter" | "notKnown";

export type DeviceLink = "notConnected" | "connecting" | "connected" | "notKnown";

export type DeviceAction = "connect" | "disconnect" | "forget";

export interface BluetoothDevice {
  /** What the calls take. Nothing to keep: after a restart of the service it may be another. */
  readonly device: string;
  readonly name: BluetoothName | undefined;
  /** 1, or more for the next with the same name. */
  readonly number: number;
  readonly kind: DeviceKind;
  readonly link: DeviceLink;
  /** The last connect ended without a connection, and nothing has happened since. */
  readonly hasFailed: boolean;
  /** 0 to 100. */
  readonly battery: number | undefined;
  /** Without it the computer would have no keyboard, or no pointer: ask before disconnecting or
   *  forgetting it. */
  readonly isLastKeyboard: boolean;
  readonly isLastPointer: boolean;
  /** What may be done with it, as the service says. */
  readonly may: readonly DeviceAction[];
}

export interface BluetoothDetails {
  readonly power: BluetoothPower;
  /** Switching Bluetooth off would leave no keyboard, or no pointer: ask before doing it. */
  readonly offLeavesNoKeyboard: boolean;
  readonly offLeavesNoPointer: boolean;
  /** In the service's order, which no change of state alters. */
  readonly devices: readonly BluetoothDevice[];
}

/** A device near by that is not paired. */
export interface FoundDevice {
  /** What `pair` takes; only for this Add. */
  readonly found: string;
  readonly name: BluetoothName | undefined;
  readonly number: number;
  readonly kind: DeviceKind;
}

/** `compare`: show `number`, then yes or no. `typeOnDevice`: show `number`, to be typed on the
 *  device; only cancel. `typeNumberHere` and `typeCodeHere`: answer with the code. `other`: a kind
 *  that is newer than this app: only cancel. */
export type QuestionKind = "compare" | "typeOnDevice" | "typeNumberHere" | "typeCodeHere" | "other";

export interface PairingQuestion {
  /** What `answer` takes. */
  readonly question: number;
  readonly kind: QuestionKind;
  /** Text, with its leading zeros. */
  readonly number: string | undefined;
  /** How many are typed, where the device tells. */
  readonly typed: number | undefined;
}

export interface Pairing {
  readonly found: string;
  /** None: say that it is pairing. */
  readonly question: PairingQuestion | undefined;
}

export type PairingEndWord = "paired" | "refusedHere" | "refusedByDevice" | "outOfReach" | "timedOut" | "notKnown";

export interface PairingEnd {
  /** Another for each end, and higher: say something once for each. */
  readonly number: number;
  readonly found: string;
  readonly name: BluetoothName | undefined;
  readonly end: PairingEndWord;
  /** With `paired`: the device in the details' list. */
  readonly device: string | undefined;
}

/** One answer of `Add`. */
export interface AddAnswer {
  readonly session: string;
  readonly isSearching: boolean;
  readonly found: readonly FoundDevice[];
  readonly pairing: Pairing | undefined;
  readonly ended: PairingEnd | undefined;
}

const VERSION = 1;
const KINDS: readonly DeviceKind[] = ["keyboard", "mouse", "headphones", "speaker", "gamepad", "phone", "computer", "other"];
const ACTIONS: readonly DeviceAction[] = ["connect", "disconnect", "forget"];
const POWERS: Readonly<Record<string, BluetoothPower>> = {
  on: "on", on_for_keyboard: "onForKeyboard", off: "off", off_by_switch: "offBySwitch", no_adapter: "noAdapter",
};
const LINKS: Readonly<Record<string, DeviceLink>> = { not_connected: "notConnected", connecting: "connecting", connected: "connected" };
const QUESTIONS: Readonly<Record<string, QuestionKind>> = {
  compare: "compare", type_on_device: "typeOnDevice", type_number_here: "typeNumberHere", type_code_here: "typeCodeHere",
};
const ENDS: Readonly<Record<string, PairingEndWord>> = {
  paired: "paired", refused_here: "refusedHere", refused_by_device: "refusedByDevice", out_of_reach: "outOfReach",
  timed_out: "timedOut", not_known: "notKnown",
};

const optional = <T>(v: unknown, read: (v: unknown) => T): T | undefined => (v === undefined ? undefined : read(v));
const readName = (v: unknown): BluetoothName => new BluetoothName(textOf(fieldsOf(v).text));
const readKind = (v: unknown): DeviceKind => {
  const word = textOf(v);
  return KINDS.find((kind) => kind === word) ?? "other";
};
/** A word that is not known here reads as `fallback`; what is no text is not an answer. */
const word = <T extends string>(words: Readonly<Record<string, T>>, v: unknown, fallback: T): T => {
  const known = wordOf(words, textOf(v));
  return known === "other" ? fallback : (known as T);
};

/** The state file's text. It throws at what is not one, a version not known here included. */
export function readBluetoothState(text: string): BluetoothState {
  const o: Fields = fieldsOf(JSON.parse(text));
  if (o.version !== VERSION) throw new Error("another version");
  return { hasAdapter: truthOf(o.has_adapter), isOn: truthOf(o.on) };
}

function readDevice(v: unknown): BluetoothDevice {
  const o = fieldsOf(v);
  const may = listOf(o.may, textOf);
  return {
    device: textOf(o.device),
    name: optional(o.name, readName),
    number: countOf(o.number),
    kind: readKind(o.kind),
    link: word(LINKS, o.link, "notKnown"),
    hasFailed: truthOf(o.has_failed),
    battery: optional(o.battery, (battery) => Math.min(100, countOf(battery))),
    isLastKeyboard: truthOf(o.is_last_keyboard),
    isLastPointer: truthOf(o.is_last_pointer),
    may: ACTIONS.filter((action) => may.includes(action)),
  };
}

/** An answer of `Watch`. */
export function readDetails(v: unknown): BluetoothDetails {
  const o = fieldsOf(v);
  return {
    power: word(POWERS, o.power, "notKnown"),
    offLeavesNoKeyboard: truthOf(o.off_leaves_no_keyboard),
    offLeavesNoPointer: truthOf(o.off_leaves_no_pointer),
    devices: listOf(o.devices, readDevice),
  };
}

function readFound(v: unknown): FoundDevice {
  const o = fieldsOf(v);
  return { found: textOf(o.found), name: optional(o.name, readName), number: countOf(o.number), kind: readKind(o.kind) };
}

function readQuestion(v: unknown): PairingQuestion {
  const o = fieldsOf(v);
  return {
    question: countOf(o.question),
    kind: word(QUESTIONS, o.kind, "other"),
    number: optional(o.number, textOf),
    typed: optional(o.typed, countOf),
  };
}

function readPairing(v: unknown): Pairing {
  const o = fieldsOf(v);
  return { found: textOf(o.found), question: optional(o.question, readQuestion) };
}

function readEnded(v: unknown): PairingEnd {
  const o = fieldsOf(v);
  return {
    number: countOf(o.number),
    found: textOf(o.found),
    name: optional(o.name, readName),
    end: word(ENDS, o.end, "notKnown"),
    device: optional(o.device, textOf),
  };
}

export function readAddAnswer(v: unknown): AddAnswer {
  const o = fieldsOf(v);
  return {
    session: textOf(o.session),
    isSearching: truthOf(o.is_searching),
    found: listOf(o.found, readFound),
    pairing: optional(o.pairing, readPairing),
    ended: optional(o.ended, readEnded),
  };
}

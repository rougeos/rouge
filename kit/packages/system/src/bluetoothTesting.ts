// A stand-in for the Bluetooth service (@rouge-kit/system/bluetooth/testing; T2224), for a canvas
// entry and for tests: the service that a script plays, in memory, with no file, no socket and no
// Node module. The client that ships reads it, so its states and its ends are the real ones.
//
//   const fake = fakeBluetooth({ devices: [{ name: "Desk keyboard", kind: "keyboard", link: "connected" }] });
//   fake.find({ name: "Headphones", kind: "headphones" });   // while something adds a device
//   fake.ask("compare", { number: "042117" });               // the pairing under way asks
//
// It is as strict as the interface file: a caller without a right is refused, an old session or
// question is `changed`, and a `code` is taken only where it belongs.
//
// A test that wants the real file and socket takes `startFakeBluetooth` (@rouge-kit/system/testing),
// which is this stand-in behind them.
import { bluetoothOver, type Bluetooth, type BluetoothWire } from "./bluetooth.ts";
import { NAME } from "./bluetoothService.ts";
import { readBluetoothState } from "./bluetoothState.ts";
import type { ServiceMethod, ServiceResult } from "./serviceCall.ts";

/** The words of the interface file, as the service writes them. */
export type FakeKind = "keyboard" | "mouse" | "headphones" | "speaker" | "gamepad" | "phone" | "computer" | "other";
export type FakeLink = "not_connected" | "connecting" | "connected";
export type FakeQuestion = "compare" | "type_on_device" | "type_number_here" | "type_code_here";
export type FakeEnd = "paired" | "refused_here" | "refused_by_device" | "out_of_reach" | "timed_out" | "not_known";
export type FakeStop = "locked" | "sleep" | "behind" | "off" | "no_adapter" | "not_running" | "too_long";

export interface FakeDevice {
  /** Without one, the device gives none. */
  readonly name?: string;
  readonly kind: FakeKind;
  readonly link?: FakeLink;
  readonly battery?: number;
  /** A connect to it fails. */
  readonly isOutOfReach?: boolean;
  /** What the caller may not do with it. */
  readonly mayNot?: readonly ("connect" | "disconnect" | "forget")[];
}

export interface FakeFound {
  readonly name?: string;
  readonly kind: FakeKind;
}

export interface FakeBluetoothStart {
  /** False: the computer has none. */
  readonly hasAdapter?: boolean;
  /** `on` if not given. `on_for_keyboard` is on; `off_by_switch` cannot be switched on. */
  readonly power?: "on" | "on_for_keyboard" | "off" | "off_by_switch";
  /** The paired devices. */
  readonly devices?: readonly FakeDevice[];
  /** The computer has a keyboard, or a pointer, that is not Bluetooth: none of the devices is the last. */
  readonly hasOtherKeyboard?: boolean;
  readonly hasOtherPointer?: boolean;
  /** `person` if not given. `setup`: a new computer's first screens, keyboards and pointers only.
   *  `stranger`: anybody else, who is refused. */
  readonly caller?: "person" | "setup" | "stranger";
}

/** One call, as the stand-in takes it, from a socket or from memory. */
export interface FakeBluetoothCall {
  readonly method: string;
  readonly parameters: Record<string, unknown>;
  readonly isFollowed: boolean;
  /** Resolves when the caller has gone. */
  readonly left: Promise<void>;
  readonly progress: (parameters: object) => void;
  readonly answer: (parameters: object) => void;
  readonly fail: (error: string, parameters?: object) => void;
  readonly close: () => void;
}

export interface FakeBluetoothControls {
  /** The calls that came, by method, in order. */
  readonly calls: () => readonly string[];
  /** Whether a device is being added: whether the computer searches and takes a pairing. */
  readonly isAdding: () => boolean;
  /** How many follow the devices now. */
  readonly watchers: () => number;
  /** A device comes near: listed, while something adds and the search is on. Gives its `found`. */
  readonly find: (found: FakeFound) => string | undefined;
  /** It is no longer heard. */
  readonly lose: (found: string) => void;
  /** The two minutes are over. */
  readonly endSearch: () => void;
  /** The pairing under way asks. */
  readonly ask: (kind: FakeQuestion, what?: { readonly number?: string; readonly typed?: number }) => void;
  /** So many of the number are typed. */
  readonly type: (typed: number) => void;
  /** The pairing under way ends. */
  readonly endPairing: (end: FakeEnd) => void;
  /** The service ends the Add. */
  readonly stopAdd: (reason: FakeStop) => void;
  readonly setAdapter: (hasAdapter: boolean) => void;
  readonly setPower: (power: "on" | "on_for_keyboard" | "off" | "off_by_switch") => void;
  /** While locked, everything that changes something is refused, and an Add is stopped. */
  readonly setLocked: (isLocked: boolean) => void;
  /** A paired device's link, as when it is switched off or comes into reach. */
  readonly setLink: (name: string | undefined, link: FakeLink, number?: number) => void;
  /** The service starts again: every connection closes unanswered, and each id is another. */
  readonly restart: () => void;
  /** The next call of `method` is done, and the connection closes before its reply. */
  readonly loseReply: (method: string) => void;
  /** Answers of Watch wait until the returned function is called, as they come at most twice a
   *  second. */
  readonly holdWatch: () => () => void;
}

export interface FakeBluetoothService extends FakeBluetoothControls {
  /** The state file's text, as the service would write it now. */
  readonly stateText: () => string;
  /** Takes a call. */
  readonly serve: (call: FakeBluetoothCall) => void;
}

const KIND_ORDER: readonly FakeKind[] = ["keyboard", "mouse", "headphones", "speaker", "gamepad", "phone", "computer", "other"];
/** What the setup of a new computer may add. */
const SETUP_KINDS: readonly FakeKind[] = ["keyboard", "mouse"];
const MAX_FOUND = 32;

interface Device extends Omit<FakeDevice, "link"> {
  id: string;
  number: number;
  link: FakeLink;
  hasFailed: boolean;
}

interface Found extends FakeFound {
  readonly id: string;
  readonly number: number;
}

interface Adding {
  readonly call: FakeBluetoothCall;
  readonly session: string;
  isSearching: boolean;
  found: Found[];
  pairing: { found: string; question?: { question: number; kind: FakeQuestion; number?: string; typed?: number } } | undefined;
  ended: Record<string, unknown> | undefined;
  ends: number;
  questions: number;
}

/** The stand-in itself. `onChange` hears after each change that its state file may say something
 *  else; it is called before the call's reply. */
export function fakeBluetoothService(start: FakeBluetoothStart = {}, onChange: () => void = () => {}): FakeBluetoothService {
  let hasAdapter = start.hasAdapter ?? true;
  let power = start.power ?? "on";
  const caller = start.caller ?? "person";
  let isLocked = false;
  let changed = 1;
  let ids = 0x1000;
  const newId = () => (++ids).toString(16);
  const devices: Device[] = [];
  const watchers = new Set<FakeBluetoothCall>();
  const calls: string[] = [];
  const lost = new Set<string>();
  let adding: Adding | undefined;
  let isHeld = false;

  const isOn = () => hasAdapter && (power === "on" || power === "on_for_keyboard");

  /** The first number that no other with the same name, or of the same kind without one, has. */
  const numberFor = (one: FakeFound) => {
    const others = [...devices, ...(adding?.found ?? [])].filter((other) =>
      one.name === undefined ? other.name === undefined && other.kind === one.kind : other.name === one.name);
    let number = 1;
    while (others.some((other) => other.number === number)) number++;
    return number;
  };

  const sorted = () => [...devices].sort((a, b) =>
    KIND_ORDER.indexOf(a.kind) - KIND_ORDER.indexOf(b.kind)
    || (a.name === undefined ? 1 : 0) - (b.name === undefined ? 1 : 0)
    || (a.name ?? "").localeCompare(b.name ?? "")
    || a.number - b.number);

  const named = (name: string | undefined) => (name === undefined ? {} : { name: { text: name } });

  const connectedOf = (kind: FakeKind) => devices.filter((d) => d.kind === kind && d.link === "connected");

  const mayOf = (device: Device) =>
    caller === "person" ? (["connect", "disconnect", "forget"] as const).filter((what) => !device.mayNot?.includes(what)) : [];

  const snapshot = () => ({
    power: !hasAdapter ? "no_adapter" : power,
    off_leaves_no_keyboard: isOn() && !start.hasOtherKeyboard && connectedOf("keyboard").length > 0,
    off_leaves_no_pointer: isOn() && !start.hasOtherPointer && connectedOf("mouse").length > 0,
    devices: !hasAdapter ? [] : sorted().map((d) => ({
      device: d.id, ...named(d.name), number: d.number, kind: d.kind, link: d.link, has_failed: d.hasFailed,
      ...(d.battery !== undefined && { battery: d.battery }),
      is_last_keyboard: !start.hasOtherKeyboard && d.kind === "keyboard" && d.link === "connected" && connectedOf("keyboard").length === 1,
      is_last_pointer: !start.hasOtherPointer && d.kind === "mouse" && d.link === "connected" && connectedOf("mouse").length === 1,
      may: mayOf(d),
    })),
  });

  const publish = () => {
    changed++;
    onChange();
    if (isHeld) return;
    for (const watcher of watchers) watcher.progress(snapshot());
  };

  const tellAdd = () => {
    if (!adding) return;
    const { call, session, isSearching, found, pairing, ended } = adding;
    call.progress({
      session, is_searching: isSearching,
      found: found.map((f) => ({ found: f.id, ...named(f.name), number: f.number, kind: f.kind })),
      ...(pairing && { pairing: structuredClone(pairing) }),
      ...(ended && { ended }),
    });
  };

  const stopAdd = (reason: FakeStop) => {
    const stopped = adding;
    adding = undefined;
    stopped?.call.fail("Stopped", { reason });
  };

  const endPairing = (end: FakeEnd) => {
    const pairing = adding?.pairing;
    if (!adding || !pairing) return;
    adding.pairing = undefined;
    const found = adding.found.find((f) => f.id === pairing.found)!;
    let device: string | undefined;
    if (end === "paired") {
      adding.found = adding.found.filter((f) => f !== found);
      device = newId();
      devices.push({ id: device, name: found.name, kind: found.kind, number: found.number, link: "connected", hasFailed: false });
      publish();
    }
    adding.ended = { number: ++adding.ends, found: found.id, ...named(found.name), end, ...(device && { device }) };
    tellAdd();
  };

  const setPower = (next: typeof power) => {
    if (next === power) return;
    power = next;
    if (!isOn()) {
      for (const device of devices) device.link = "not_connected";
      stopAdd("off");
    }
    publish();
  };

  /** Why nothing can be done with the adapter as it is. */
  const unavailable = () =>
    !hasAdapter ? "no_adapter" : power === "off_by_switch" ? "held_off" : power === "off" ? "off" : undefined;

  const serve = (call: FakeBluetoothCall) => {
    const { method, parameters } = call;
    calls.push(method);
    const isLost = lost.delete(method);
    const done = () => (isLost ? call.close() : call.answer({}));
    const refuse = (reason: string, field?: string) => call.fail("Refused", { reason, ...(field && { field }) });
    const cannot = (reason: string) => call.fail("Unavailable", { reason });
    if (caller === "stranger") return refuse("not_allowed");

    if (method === "Watch") {
      if (!call.isFollowed) return call.fail("BadRequest");
      watchers.add(call);
      void call.left.then(() => watchers.delete(call));
      return call.progress(snapshot());
    }
    if (isLocked) return refuse("locked");

    if (method === "SetPower") {
      const on = parameters.on;
      if (typeof on !== "boolean") return call.fail("BadRequest");
      if (!hasAdapter) return cannot("no_adapter");
      if (on && power === "off_by_switch") return cannot("held_off");
      setPower(on ? (power === "on_for_keyboard" ? power : "on") : power === "off_by_switch" ? power : "off");
      return done();
    }

    if (method === "Connect" || method === "Disconnect" || method === "Forget") {
      const why = unavailable();
      if (why) return cannot(why);
      const device = devices.find((d) => d.id === parameters.device);
      if (!device) return refuse("changed");
      const what = method.toLowerCase() as "connect" | "disconnect" | "forget";
      if (!mayOf(device).includes(what)) return refuse("not_allowed");
      if (method === "Connect") {
        if (device.isOutOfReach && device.link !== "connected") {
          device.hasFailed = true;
          publish();
          return cannot("failed");
        }
        device.hasFailed = false;
        if (device.link !== "connected") {
          device.link = "connected";
          publish();
        }
      } else if (method === "Disconnect") {
        if (device.link !== "not_connected") {
          device.link = "not_connected";
          device.hasFailed = false;
          publish();
        }
      } else {
        devices.splice(devices.indexOf(device), 1);
        publish();
      }
      return done();
    }

    if (method === "Add") {
      if (!call.isFollowed) return call.fail("BadRequest");
      const why = unavailable();
      if (why) return cannot(why);
      if (adding) return cannot("busy");
      const mine: Adding = { call, session: newId(), isSearching: true, found: [], pairing: undefined, ended: undefined, ends: 0, questions: 0 };
      adding = mine;
      void call.left.then(() => {
        if (adding === mine) adding = undefined;
      });
      return tellAdd();
    }

    if (method !== "Pair" && method !== "Answer" && method !== "Cancel" && method !== "Search") return call.fail("BadRequest");
    if (!adding || parameters.session !== adding.session) return refuse("changed");
    if (method === "Search") {
      adding.isSearching = true;
      tellAdd();
      return done();
    }
    if (method === "Cancel") {
      endPairing("refused_here");
      return done();
    }
    if (method === "Pair") {
      const found = adding.found.find((f) => f.id === parameters.found);
      if (!found) return refuse("changed");
      if (adding.pairing) return cannot("busy");
      adding.pairing = { found: found.id };
      tellAdd();
      return done();
    }
    const question = adding.pairing?.question;
    if (!question || parameters.question !== question.question) return refuse("changed");
    const { is_yes: isYes, code } = parameters;
    if (typeof isYes !== "boolean") return call.fail("BadRequest");
    const takes = question.kind === "type_number_here" ? /^\d{6}$/ : question.kind === "type_code_here" ? /^.{1,16}$/ : undefined;
    // The typing is the yes: there is nothing to say yes to.
    if (isYes && question.kind === "type_on_device") return refuse("value", "is_yes");
    if (takes && isYes ? typeof code !== "string" || !takes.test(code) : code !== undefined) return refuse("value", "code");
    if (!isYes) endPairing("refused_here");
    else {
      adding.pairing = { found: adding.pairing!.found };
      tellAdd();
    }
    return done();
  };

  for (const device of start.devices ?? []) {
    devices.push({ ...device, id: newId(), number: numberFor(device), link: device.link ?? "not_connected", hasFailed: false });
  }

  return {
    serve,
    stateText: () => JSON.stringify({ version: 1, has_adapter: hasAdapter, on: isOn(), changed }),
    calls: () => calls,
    isAdding: () => adding !== undefined,
    watchers: () => watchers.size,
    find: (one) => {
      if (!adding || !adding.isSearching || adding.pairing) return undefined;
      if (caller === "setup" && !SETUP_KINDS.includes(one.kind)) return undefined;
      if (adding.found.length >= MAX_FOUND) return undefined;
      // Without a name only keyboards and mice are listed.
      if (one.name === undefined && !SETUP_KINDS.includes(one.kind)) return undefined;
      const found: Found = { ...one, id: newId(), number: numberFor(one) };
      adding.found = [...adding.found, found];
      tellAdd();
      return found.id;
    },
    lose: (id) => {
      if (!adding || adding.pairing?.found === id) return;
      adding.found = adding.found.filter((f) => f.id !== id);
      tellAdd();
    },
    endSearch: () => {
      if (!adding) return;
      adding.isSearching = false;
      tellAdd();
    },
    ask: (kind, what = {}) => {
      if (!adding?.pairing) return;
      adding.pairing.question = { question: ++adding.questions, kind, ...what };
      tellAdd();
    },
    type: (typed) => {
      if (!adding?.pairing?.question) return;
      adding.pairing.question = { ...adding.pairing.question, typed };
      tellAdd();
    },
    endPairing,
    stopAdd,
    setAdapter: (next) => {
      if (next === hasAdapter) return;
      hasAdapter = next;
      if (!next) stopAdd("no_adapter");
      publish();
    },
    setPower,
    setLocked: (next) => {
      isLocked = next;
      if (next) stopAdd("locked");
    },
    setLink: (name, link, number = 1) => {
      const device = devices.find((d) => d.name === name && d.number === number);
      if (!device) return;
      device.link = link;
      device.hasFailed = false;
      publish();
    },
    restart: () => {
      const open = [...watchers, ...(adding ? [adding.call] : [])];
      watchers.clear();
      adding = undefined;
      for (const device of devices) device.id = newId();
      for (const call of open) call.close();
    },
    loseReply: (method) => void lost.add(method),
    holdWatch: () => {
      isHeld = true;
      return () => {
        isHeld = false;
        for (const watcher of watchers) watcher.progress(snapshot());
      };
    },
  };
}

export interface FakeBluetooth extends FakeBluetoothControls {
  /** `bluetooth`, asked of this stand-in. */
  readonly bluetooth: Bluetooth;
  /** The service is not there, as where Bluetooth's service was never built: nothing can be asked. */
  readonly end: () => void;
  readonly start: () => void;
}

let count = 0;

/** A stand-in for the Bluetooth service, in memory. Every answer comes a turn later, never at once. */
export function fakeBluetooth(options: FakeBluetoothStart = {}): FakeBluetooth {
  const followed = new Set<() => void>();
  const tellFiles = () => queueMicrotask(() => {
    for (const look of [...followed]) look();
  });
  const service = fakeBluetoothService(options, tellFiles);
  const open = new Set<() => void>();
  let isRunning = true;
  /** A path of its own, as it names this stand-in among the sources. */
  const path = `stand-in ${++count}`;

  const exchange = <P extends object, R>(
    method: ServiceMethod<P, R>, parameters: P, signal: AbortSignal | undefined, onProgress: ((value: R) => void) | undefined,
  ) => new Promise<ServiceResult<R>>((resolve) => {
    if (!isRunning) return resolve({ kind: "notSent", reason: "noService" });
    let isOver = false;
    let leave = () => {};
    const left = new Promise<void>((gone) => {
      leave = gone;
    });
    const end = (result: ServiceResult<R>) => queueMicrotask(() => {
      if (isOver) return;
      isOver = true;
      open.delete(close);
      signal?.removeEventListener("abort", stop);
      leave();
      resolve(result);
    });
    const close = () => end({ kind: "unknown", reason: "closed" });
    const stop = () => end({ kind: "unknown", reason: "stopped" });
    signal?.addEventListener("abort", stop);
    open.add(close);
    /** As it comes over a socket: a copy, without what is undefined. */
    const read = (value: object) => method.read(JSON.parse(JSON.stringify(value)));
    service.serve({
      method: method.method,
      parameters: JSON.parse(JSON.stringify(parameters)),
      isFollowed: onProgress !== undefined,
      left,
      progress: (value) => queueMicrotask(() => {
        if (!isOver) onProgress?.(read(value));
      }),
      answer: (value) => end({ kind: "done", value: read(value) }),
      fail: (error, parameters = {}) => end({ kind: "failed", error: `${NAME}.${error}`, parameters: parameters as Record<string, unknown> }),
      close,
    });
  });

  const wire: BluetoothWire = {
    service: { interface: NAME, socket: { path } },
    call: (method, parameters, callOptions) => exchange(method, parameters, callOptions?.signal, undefined),
    follow: (method, parameters, followOptions) => exchange(method, parameters, followOptions.signal, followOptions.onProgress),
    followState: (onValue, onNoService, onUnknown) => {
      let last: string | undefined;
      let isOver = false;
      const look = () => {
        if (isOver) return;
        const text = isRunning ? service.stateText() : undefined;
        const value = text === undefined ? undefined : readBluetoothState(text);
        const told = JSON.stringify(value) ?? "noService";
        if (told === last) return;
        last = told;
        if (value === undefined) onNoService();
        else onValue(value);
      };
      followed.add(look);
      queueMicrotask(look);
      return {
        end: () => {
          isOver = true;
          followed.delete(look);
        },
        refresh: async () => look(),
        readNow: async () => (isRunning ? { kind: "value", value: readBluetoothState(service.stateText()) } : { kind: "unknown" }),
      };
    },
  };

  const { serve: _serve, stateText: _stateText, ...controls } = service;
  return {
    ...controls,
    bluetooth: bluetoothOver(wire),
    end: () => {
      isRunning = false;
      service.restart();
      for (const close of [...open]) close();
      tellFiles();
    },
    start: () => {
      isRunning = true;
      tellFiles();
    },
  };
}

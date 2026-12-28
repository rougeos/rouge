// The computer's Bluetooth, as the desktop and the setup ask for it (T2224): the base's Bluetooth
// service (T2252, com.rougeos.Bluetooth in os/services/bluetooth), which alone speaks to what drives
// it. `bluetooth.state` is what an icon needs, from the file; `bluetooth.details` the power and the
// devices, followed only while somebody reads them; `setPower`, `connect`, `disconnect` and `forget`
// what can be asked; `bluetooth.add()` pairing a new device.
//
// A screen shows the details, never what a call said. A call's end changes nothing that is shown; a
// call that is `done` resolves once the details show what it did, or a second later, so that a control
// does not jump back for a moment.
//
// A device's name is in no log line and no error.
import { bluetoothAdd, type BluetoothAdd } from "./bluetoothAdd.ts";
import { bluetoothFailureOf, CALL_MS, MAX_BYTES, NAME, type BluetoothResult } from "./bluetoothService.ts";
import { readBluetoothState, readDetails, type BluetoothDetails, type BluetoothState } from "./bluetoothState.ts";
import { followAlways } from "./followAlways.ts";
import { callService, followService, type ServiceAddress, type ServiceMethod } from "./serviceCall.ts";
import type { OwnSource } from "./sources.ts";
import { followStateFile, reread, type FollowedState } from "./stateFile.ts";

export { deviceName, quotedDeviceName, type NamedBluetoothDevice } from "./bluetoothNames.ts";
export { BluetoothName } from "./bluetoothState.ts";
export type {
  BluetoothDetails, BluetoothDevice, BluetoothPower, BluetoothState, DeviceAction, DeviceKind, DeviceLink, FoundDevice, Pairing,
  PairingEnd, PairingEndWord, PairingQuestion, QuestionKind,
} from "./bluetoothState.ts";
export type { BluetoothRefusal, BluetoothResult, BluetoothUnavailable } from "./bluetoothService.ts";
export type { AddEndReason, AddState, AnswerResult, BluetoothAdd } from "./bluetoothAdd.ts";

export interface Bluetooth {
  /** `noService`: there is no Bluetooth service here. It and `unknown` are not "no Bluetooth". */
  readonly state: OwnSource<BluetoothState>;
  /** Not known while it is not connected, and after a break it comes back by itself. */
  readonly details: OwnSource<BluetoothDetails>;
  /** For the whole computer. May take 15 seconds. */
  readonly setPower: (isOn: boolean) => Promise<BluetoothResult>;
  /** May take 40 seconds. A caller that leaves does not stop it. */
  readonly connect: (device: string) => Promise<BluetoothResult>;
  readonly disconnect: (device: string) => Promise<BluetoothResult>;
  /** The computer forgets the device, for everybody who uses it. */
  readonly forget: (device: string) => Promise<BluetoothResult>;
  /** A new pairing window's call: nothing is sent until its state is read. */
  readonly add: () => BluetoothAdd;
}

/** How the service is reached: over its file and socket, or a stand-in's memory. */
export interface BluetoothWire {
  readonly service: ServiceAddress;
  readonly call: typeof callService;
  readonly follow: typeof followService;
  readonly followState: (onValue: (value: BluetoothState) => void, onNoService: () => void, onUnknown: () => void) => FollowedState;
}

export interface BluetoothPlaces {
  /** The state file. */
  readonly file: string;
  readonly socket: string;
}

/** The wait that the interface asks for. */
const CONNECT_MS = 40_000;
/** The first answer to `Watch` comes at once; the next ones when something changes. */
const FIRST_WATCH_MS = 10_000;
/** How long a done call waits for the details that show it: they come at most twice a second. */
const SHOWN_MS = 1000;
/** The file is under 200 bytes. */
const MAX_FILE = 4096;

export function bluetoothOver(wire: BluetoothWire): Bluetooth {
  const { service } = wire;
  const watch: ServiceMethod<Record<string, never>, BluetoothDetails> = {
    service, method: "Watch", read: readDetails, isSubscription: true, timeoutMs: FIRST_WATCH_MS, maxBytes: MAX_BYTES,
  };
  const method = <P extends object>(name: string, timeoutMs: number): ServiceMethod<P, unknown> => ({ service, method: name, timeoutMs, read: (v) => v });
  const setPower = method<{ readonly on: boolean }>("SetPower", CALL_MS);
  const connect = method<{ readonly device: string }>("Connect", CONNECT_MS);
  const disconnect = method<{ readonly device: string }>("Disconnect", CALL_MS);
  const forget = method<{ readonly device: string }>("Forget", CALL_MS);

  /** The last details told, while they are followed and known. */
  let details: BluetoothDetails | undefined;
  const waiting = new Set<() => void>();
  const files = new Set<FollowedState>();

  const state: OwnSource<BluetoothState> = {
    family: `bluetooth state ${JSON.stringify(service.socket)}`,
    name: "bluetooth.state",
    observe: (onValue, onNoService, onUnknown) => {
      const followed = wire.followState(onValue, onNoService, onUnknown);
      files.add(followed);
      return () => {
        files.delete(followed);
        followed.end();
      };
    },
  };

  const took = (told: BluetoothDetails | undefined) => {
    details = told;
    for (const look of [...waiting]) look();
  };

  const detailsSource: OwnSource<BluetoothDetails> = {
    family: `bluetooth details ${JSON.stringify(service.socket)}`,
    name: "bluetooth.details",
    observe: (onValue, onNoService, onUnknown) => {
      const end = followAlways(watch, {
        name: "bluetooth.details",
        follow: wire.follow,
        onValue: (value) => {
          onValue(value);
          took(value);
        },
        onLost: () => took(undefined),
        onNoService,
        onUnknown,
      });
      return () => {
        end();
        took(undefined);
      };
    },
  };

  /** Resolves once the details show what was done, or cannot be waited for. */
  const shown = (isShown: (details: BluetoothDetails) => boolean) => new Promise<void>((resolve) => {
    const look = () => {
      if (details !== undefined && !isShown(details)) return;
      clearTimeout(wait);
      waiting.delete(look);
      resolve();
    };
    const wait = setTimeout(() => {
      waiting.delete(look);
      resolve();
    }, SHOWN_MS);
    waiting.add(look);
    look();
  });

  /** One call, once. */
  const call = async <P extends object>(
    of: ServiceMethod<P, unknown>, parameters: P, isShown: (details: BluetoothDetails) => boolean,
  ): Promise<BluetoothResult> => {
    const result = await wire.call(of, parameters);
    // Nothing reached the service, so there is nothing new to read.
    if (result.kind !== "notSent") await reread(files);
    if (result.kind !== "done") return bluetoothFailureOf(result);
    await shown(isShown);
    return { kind: "done" };
  };

  const linkOf = (details: BluetoothDetails, device: string) => details.devices.find((d) => d.device === device)?.link;

  return {
    state,
    details: detailsSource,
    setPower: (isOn) => call(setPower, { on: isOn }, ({ power }) => (power === "on" || power === "onForKeyboard") === isOn),
    connect: (device) => call(connect, { device }, (now) => linkOf(now, device) === "connected"),
    disconnect: (device) => call(disconnect, { device }, (now) => linkOf(now, device) !== "connected"),
    forget: (device) => call(forget, { device }, (now) => linkOf(now, device) === undefined),
    add: () => bluetoothAdd(wire),
  };
}

/** The service at `places`: for a test, a stand-in's. An app takes `bluetooth`. */
export function bluetoothAt({ file, socket }: BluetoothPlaces): Bluetooth {
  return bluetoothOver({
    service: { interface: NAME, socket: { path: socket } },
    call: callService,
    follow: followService,
    followState: (onValue, onNoService, onUnknown) =>
      followStateFile({ file, maxBytes: MAX_FILE, read: readBluetoothState }, onValue, onNoService, onUnknown),
  });
}

/** Where the service is. */
export const bluetooth: Bluetooth = bluetoothAt({ file: "/run/rouge/bluetooth/state.json", socket: "/run/rouge-bluetooth/socket" });
export { useAddDevice, type AddDevice } from "./useAddDevice.ts";

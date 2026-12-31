// What the calls of the Bluetooth service share (com.rougeos.Bluetooth): its name, its limits and the
// words for how a call ended.
import { callFailureOf, type CallFailure } from "./serviceEnd.ts";
import type { ServiceResult } from "./serviceCall.ts";

export type BluetoothRefusal = "notAllowed" | "locked" | "changed" | "value" | "other";
export type BluetoothUnavailable = "noAdapter" | "off" | "heldOff" | "notRunning" | "busy" | "failed" | "noService" | "notSent" | "other";

/** How a call ended. */
export type BluetoothResult = { readonly kind: "done" } | CallFailure<BluetoothRefusal, BluetoothUnavailable>;

export const NAME = "com.rougeos.Bluetooth";
/** The service answers each of these at once. */
export const CALL_MS = 15_000;
export const MAX_BYTES = 256 * 1024;

const REFUSED: Readonly<Record<string, BluetoothRefusal>> = { not_allowed: "notAllowed", locked: "locked", changed: "changed", value: "value" };
const UNAVAILABLE: Readonly<Record<string, BluetoothUnavailable>> = {
  no_adapter: "noAdapter", off: "off", held_off: "heldOff", not_running: "notRunning", busy: "busy", failed: "failed",
};

export function bluetoothFailureOf(result: Exclude<ServiceResult<unknown>, { readonly kind: "done" }>): CallFailure<BluetoothRefusal, BluetoothUnavailable> {
  return callFailureOf(result, NAME, REFUSED, UNAVAILABLE);
}

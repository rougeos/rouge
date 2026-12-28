// Pairing for as long as the component that calls this is on screen: call it in the pairing window, not
// in what outlives it. The computer searches from then on, and leaving cancels everything.
import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import { bluetooth, type AddState, type Bluetooth, type BluetoothAdd, type PairingEnd } from "./bluetooth.ts";

export interface AddDevice extends Pick<BluetoothAdd, "pair" | "answer" | "cancel" | "searchAgain" | "close"> {
  readonly state: AddState;
}

/** `onPairingEnd` hears each end of a pairing once. */
export function useAddDevice(onPairingEnd?: (end: PairingEnd) => void, of: Bluetooth = bluetooth): AddDevice {
  const [add] = useState(of.add);
  const hear = useRef(onPairingEnd);
  useEffect(() => {
    hear.current = onPairingEnd;
  });
  useEffect(() => add.onPairingEnd((end) => hear.current?.(end)), [add]);
  const state = useSyncExternalStore(add.subscribe, add.current);
  return { state, pair: add.pair, answer: add.answer, cancel: add.cancel, searchAgain: add.searchAgain, close: add.close };
}

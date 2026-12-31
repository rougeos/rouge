// The words for a Bluetooth device, the same in every app and on the desktop: its name, or the word for
// its kind where it gives none, and its number when that is not 1.
import { t, type Text } from "@rouge-kit/intl";
import type { BluetoothDevice, DeviceKind } from "./bluetoothState.ts";
import { isolated, numbered } from "./strangerName.ts";

/** What names a device, as of a listed one, a found one or the end of a pairing that has its kind. */
export type NamedBluetoothDevice = Pick<BluetoothDevice, "name" | "kind" | "number">;

function kindWord(kind: DeviceKind): Text {
  switch (kind) {
    case "keyboard":
      return t({ note: "A Bluetooth device without a name, by its kind" })`Keyboard`;
    case "mouse":
      return t({ note: "A Bluetooth device without a name, by its kind: a mouse or another pointer" })`Mouse`;
    case "headphones":
      return t({ note: "A Bluetooth device without a name, by its kind: headphones or a headset" })`Headphones`;
    case "speaker":
      return t({ note: "A Bluetooth device without a name, by its kind: a loudspeaker" })`Speaker`;
    case "gamepad":
      return t({ note: "A Bluetooth device without a name, by its kind: a controller for games" })`Game Controller`;
    case "phone":
      return t({ note: "A Bluetooth device without a name, by its kind" })`Phone`;
    case "computer":
      return t({ note: "A Bluetooth device without a name, by its kind" })`Computer`;
    case "other":
      return t({ note: "A Bluetooth device without a name, of no kind that is known" })`Device`;
  }
}

/** A device's name as a row shows it. */
export function deviceName({ name, kind, number }: NamedBluetoothDevice): Text {
  return numbered(name ? isolated(name.text) : kindWord(kind), number);
}

/** A device's name as it stands in a sentence: a name of its own in quotation marks, the word for a kind
 *  without. */
export function quotedDeviceName({ name, kind, number }: NamedBluetoothDevice): Text {
  if (!name) return numbered(kindWord(kind), number);
  // A message takes the direction characters out of a value and isolates it itself.
  const own = name.text;
  return numbered(t({ note: "A device's own name inside a sentence, in this language's quotation marks" })`“${own}”`, number);
}

// The words for a sound output or input, the same in every app and on the desktop: a socket of the
// computer by its kind, in the person's language, and what has a name of its own by that name.
import { t, type Text } from "@rouge-kit/intl";
import type { SoundDevice, SoundDeviceKind } from "./sources.ts";
import { isolated } from "./strangerName.ts";

/** What names an output or an input: one of a list, or the output in use. */
export type NamedSoundDevice = Pick<SoundDevice, "name" | "kind" | "number">;

function kindWord(kind: SoundDeviceKind): Text {
  switch (kind) {
    case "headphones":
      return t({ note: "A sound output: the computer's socket for headphones" })`Headphones`;
    case "line-out":
      return t({ note: "A sound output: the computer's socket for an amplifier or powered speakers" })`Line Out`;
    case "speakers":
      return t({ note: "A sound output: the computer's own speakers" })`Speakers`;
    case "digital-output":
      return t({ note: "A sound output: the computer's optical or coaxial socket" })`Digital Output`;
    case "digital-input":
      return t({ note: "A sound input: the computer's optical or coaxial socket" })`Digital Input`;
    case "microphone":
      return t({ note: "A sound input: the computer's own microphone or its socket for one" })`Microphone`;
    case "headset-microphone":
      return t({ note: "A sound input: the microphone of a headset in the computer's socket" })`Headset Microphone`;
    case "line-in":
      return t({ note: "A sound input: the computer's socket for a player or another device" })`Line In`;
    case "screen":
      return t({ note: "A sound output: the speakers of a display that tells no name of its own" })`Screen`;
    case "built-in":
      return t({ note: "A sound output or input of the computer whose sockets are of several kinds" })`Built-in Audio`;
  }
}

/** A device's name as it is shown; undefined where it has none. Without a kind it is the device's own,
 *  which holds its number already ("Studio Display 2"). Not for an order or a key: it changes with
 *  the language. */
export function soundDeviceName({ name, kind, number }: NamedSoundDevice): Text | undefined {
  if (!kind) return name ? isolated(name) : undefined;
  const word = kindWord(kind);
  return number !== undefined && number > 1
    ? t({ note: "Two sound outputs or inputs are of the same kind: this is the second, third and so on (Headphones 2)" })`${word} ${number}`
    : word;
}

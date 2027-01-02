// The accent colors offered (D62), as the approved design lists them (T372): the chooser's swatches.
import { t, type Text } from "@rouge-kit/intl";

export interface Accent {
  readonly id: string;
  readonly name: Text;
  /** `#rrggbb` in lower case, as it is written. */
  readonly color: string;
}

export const ACCENTS: readonly Accent[] = [
  { id: "yellow", name: t`Yellow`, color: "#f0b100" },
  { id: "orange", name: t`Orange`, color: "#f97316" },
  { id: "red", name: t`Red`, color: "#e5484d" },
  { id: "pink", name: t`Pink`, color: "#e93d82" },
  { id: "violet", name: t`Violet`, color: "#8e4ec6" },
  { id: "blue", name: t`Blue`, color: "#0090ff" },
  { id: "teal", name: t`Teal`, color: "#12a594" },
  { id: "green", name: t`Green`, color: "#30a46c" },
  { id: "graphite", name: t`Graphite`, color: "#8b8d98" },
];

/** What the computer goes by while no accent is set. */
export const DEFAULT_ACCENT = ACCENTS[0]!.color;

// A name too long for its row: an ellipsis, as today, or a fade at its end (T1626).
import { entry } from "@rouge-kit/canvas";
import { LongNames } from "./longNames.tsx";

export const Compare = entry("Long names: fade or ellipsis (compare)", () => <LongNames />,
  { group: "Prototypes/Text", size: [916, 880], padding: 24, background: "window" });

// Names too long for their rows, as the library draws them: faded at their ends (T1626).
import { entry } from "@rouge-kit/canvas";
import { LongNames } from "./longNames.tsx";

export const Compare = entry("Long names", () => <LongNames />,
  { group: "Prototypes/Text", size: [916, 880], padding: 24, background: "window" });

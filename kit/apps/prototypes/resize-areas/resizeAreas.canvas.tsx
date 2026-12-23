// Window resize areas (T448): where a window resizes, to try with the pointer and tune, for the
// owner's design round (kit/docs/design-rounds.md). The areas are the compositor's own rule,
// ported (grips.ts; test/grips.test.mjs replays its unit tests), with the values the compositor's
// control socket takes; what is settled here is applied to the compositor's defaults separately.
import { entry } from "@rouge-kit/canvas";
import { ResizeAreas } from "./resizeAreas.tsx";

export const WindowResizeAreas = entry("Window resize areas: try and tune", () => <ResizeAreas testID="resize-areas" />,
  { group: "Prototypes/Windows", size: [1164, 760], padding: 24 });

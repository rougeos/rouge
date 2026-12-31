// An entry with one knob of each kind, for the canvas's controls (test/focus.py).
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { Column } from "@rouge-kit/components";
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

const Sheet = tiwi(Column)`
  gap-2
`;

const Value = tiwi.text`
  text-primary
`;

//
// Component.
//

const Values: FC = () => {
  const k = useKnobs({
    yellowRing: false,
    size: knob<string>("regular", ["small", "regular", "large"]),
    picture: knob<string>("gold", ["gold", "snow", "forest", "harbour", "desert", "night"]),
    title: "Lock screen",
    corners: 16,
  });

  return (
    <Sheet role="none">
      {Object.entries(k).map(([name, value]) => <Value key={name} testID={`value-${name}`}>{`${name}: ${String(value)}`}</Value>)}
    </Sheet>
  );
};

//
// Entries.
//

export const Knobs = entry("Knobs", () => <Values />, { group: "Canvas", size: [480, 240], hidden: true });

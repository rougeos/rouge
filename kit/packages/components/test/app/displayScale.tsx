// The scale of the display a component is shown on (test/display_scale.py, T762), in a window or,
// with DISPLAY_SCALE_MODE=surface, in a bar at the top of the display. One component reads it, and
// a sibling does not: each writes a line to DISPLAY_SCALE_OUT at every render.
import { appendFileSync } from "node:fs";
import type { FC } from "react";
import { render, ShellSurface, useDisplayScale } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const IS_SURFACE = process.env.DISPLAY_SCALE_MODE === "surface";
const OUT = process.env.DISPLAY_SCALE_OUT ?? "";

const note = (line: object) => {
  if (OUT) appendFileSync(OUT, JSON.stringify(line) + "\n");
};

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  w-full
  h-[28px]
  bg-surface-1
`;

const Line = tiwi.text`
  px-[12px]
  text-xs
  text-primary
`;

//
// Component.
//

const Reader: FC = () => {
  const scale = useDisplayScale();
  note({ reader: scale });
  return <Line testID="scale">{String(scale)}</Line>;
};

const Other: FC = () => {
  note({ other: true });
  return <Line>Other</Line>;
};

const App: FC = () => {
  const page = (
    <Page>
      <Reader />
      <Other />
    </Page>
  );
  if (!IS_SURFACE) return page;
  return (
    <ShellSurface name="display-scale" level="aboveWindows" edge="top" thickness={28}>
      {page}
    </ShellSurface>
  );
};

render(<App />);

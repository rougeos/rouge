// The development strip itself: one button per app of the play set, along the bottom edge, above
// the windows, with the space it takes kept free of them (a maximized window stops above it). It
// never takes the keyboard. Plain on purpose: a development aid, not a design; in the window
// chrome's colour with ordinary buttons, so that it reads like a toolbar and nothing more.
import type { FC } from "react";
import { ShellSurface } from "@rouge-kit/react";
import { Button, Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { useAskingApps } from "./useAskingApps.ts";
import { useDevApps } from "./useDevApps.ts";

//
// Constants.
//

// The strip's height in points: a small button (20), the row's padding above and below (6 each)
// and its top border (1). Declared, so that its space is kept from the session's first windows
// before the strip has drawn anything (T390).
const THICKNESS = 33;

//
// Style.
//

const Strip = tiwi(Row)`
  items-center
  gap-2
  px-3
  py-1.5
  bg-chrome
  border-t
  border-line-0
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

// One line whatever an app calls itself, and a paragraph of its own.
const Asking = tiwi.text`
  flex-1
  min-w-0
  text-xs
  font-semibold
  text-end
  truncate
`;

//
// Component.
//

export const DevStrip: FC = () => {
  const { apps, listProblem, open } = useDevApps();
  const { names } = useAskingApps();

  return (
    <ShellSurface name="dev-strip" level="aboveWindows" edge="bottom" isSpaceReserved thickness={THICKNESS} keyboard="never">
      <Strip>
        <Caption>Development: open</Caption>
        {apps.map(app => (
          <Button key={app.name} size="small" testID={`open-${app.name}`} onPress={() => open(app.name)}>
            {app.label}
          </Button>
        ))}
        {listProblem !== undefined && <Caption>No list of apps: {listProblem}</Caption>}
        {names.length > 0 && <Asking testID="asking">Asking for attention: {names.join(", ")}</Asking>}
      </Strip>
    </ShellSurface>
  );
};

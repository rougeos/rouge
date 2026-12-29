// Where a window's title stands in its bar, between the window's controls and the bar's end: the
// window frame's (windowFrame.tsx) and the desktop painter's (desktop/apps/shell-painter), so that the
// two follow one rule. It is centered in the window while it fits so, then moved toward the end
// away from the controls, and only then faded. No gap is in the row, so an empty spacer takes no
// room.
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";
import { WindowTitle } from "./windowTitle.tsx";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

export interface WindowTitleRowProps {
  readonly title: Text;
  /** How much more of the bar is taken before the row than after it (after it than before it,
   *  with the controls at the end), in points: what centering in the window makes up for. */
  readonly balance: number;
  /** Where the window controls are. */
  readonly controls: "start" | "end";
  readonly isInactive?: boolean;
  /** The controls are the window's own (an app's own window): the balance is kept only while the
   *  window shows them. */
  readonly isForWindowControls?: boolean;
}

//
// Style.
//

const Row = tiwi.view`
  flex
  flex-row
  items-center
  flex-1
  min-w-0
`;

const Spacer = tiwi.view`
  flex-1
  min-w-0
`;

// Not shrunk beside the balance, which gives up all its room before the title loses any.
const Room = tiwi.view`
  shrink-0
  max-w-full
`;

const Balance = tiwi.view`
  shrink
  min-w-0
`;

//
// Component.
//

export const WindowTitleRow: FC<WindowTitleRowProps> = props => {
  const { title, balance, controls, isInactive, isForWindowControls } = props;

  return (
    <Row>
      <Spacer />
      {controls === "end" ? <Balance needsWindowControls={isForWindowControls} style={{ w: balance }} /> : undefined}
      <Room>
        <WindowTitle title={title} isInactive={isInactive} />
      </Room>
      {controls === "start" ? <Balance needsWindowControls={isForWindowControls} style={{ w: balance }} /> : undefined}
      <Spacer />
    </Row>
  );
};

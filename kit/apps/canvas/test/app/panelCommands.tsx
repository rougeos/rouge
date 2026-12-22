// The Commands page's two-panel example under test (test/commands.py; T094, D220): the same
// component the canvas shows, in a window of its own, as an app opens, so that its first list
// takes the focus at start (the canvas's stage ignores that: an entry is a preview).
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { PanelCommands } from "../../examples/tsx/panelCommands.tsx";

//
// Style.
//

const Stage = tiwi.view`
  flex
  w-full
  h-full
  p-3
  bg-surface-3
`;

render(
  <Stage>
    <PanelCommands />
  </Stage>,
);

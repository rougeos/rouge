// Pasting into a piece of the shell (test/paste_surfaces.py, T2429): a bar with a field.
import { type FC } from "react";
import { render, ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  p-2
  bg-surface-1
`;

const Field = tiwi.input`
  w-60
  h-8
  bg-fill-2
`;

//
// Component.
//

const Bar: FC = () => (
  <ShellSurface name="paste-bar" level="aboveWindows" edge="top" isSpaceReserved thickness={60} keyboard="onPress">
    <Page>
      <Field testID="layer" aria-label="Layer" />
    </Page>
  </ShellSurface>
);

render(<Bar />);

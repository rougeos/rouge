// Pasting into a piece of the shell (test/paste_surfaces.py, T2429): a program with a surface and a
// window of its own, a field in each.
import { type FC } from "react";
import { render, ShellSurface, Window } from "@rouge-kit/react";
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

const Program: FC = () => (
  <>
    <ShellSurface name="paste-bar" level="aboveWindows" edge="top" isSpaceReserved thickness={60} keyboard="onPress">
      <Page>
        <Field testID="layer" aria-label="Layer" />
      </Page>
    </ShellSurface>
    <Window title="Paste" onClose={() => {}}>
      <Page>
        <Field testID="own" aria-label="Own" />
      </Page>
    </Window>
  </>
);

render(<Program />);

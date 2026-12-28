// Pasting into a piece of the shell (test/paste_surfaces.py, T2429): a bar with a field, and a
// popover with another.
import { useState, type FC } from "react";
import { render, ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Popover } from "../../src/index.ts";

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

const Row = tiwi.view`
  flex
  flex-row
  gap-2
`;

const Field = tiwi.input`
  w-60
  h-8
  bg-fill-2
`;

//
// Component.
//

const Bar: FC = () => {
  const [isOpen, setIsOpen] = useState(false);
  return (
    <ShellSurface name="paste-bar" level="aboveWindows" edge="top" isSpaceReserved thickness={60} keyboard="onPress">
      <Page>
        <Row>
          <Field testID="layer" aria-label="Layer" />
          <Button testID="open" onPress={() => setIsOpen(true)}>More</Button>
        </Row>
      </Page>
      {isOpen && (
        <Popover label="More" anchor="open" testID="pop" onClose={() => setIsOpen(false)}>
          <Field testID="popped" aria-label="Popped" />
        </Popover>
      )}
    </ShellSurface>
  );
};

render(<Bar />);

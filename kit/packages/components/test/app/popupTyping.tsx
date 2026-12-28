// What is typed in a popover's field is drawn (test/popup_typing.py, T2465): a bar with a popover.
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
  items-start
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

const Bar: FC = () => {
  const [isOpen, setIsOpen] = useState(false);
  return (
    <ShellSurface name="typing-bar" level="aboveWindows" edge="top" isSpaceReserved thickness={60} keyboard="onPress">
      <Page>
        <Button testID="open" onPress={() => setIsOpen(true)}>More</Button>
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

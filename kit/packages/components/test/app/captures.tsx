// What stays out of captures (test/captures.py, T1139): a password field in a scroll view, which scrolls,
// moves and goes; the window hidden from its start (CAPTURES_HIDDEN=1) or by a button; and a popover with
// a password field of its own, taller than the window with CAPTURES_TALL=1.
import { useState, type FC } from "react";
import { render, usePassword, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, PasswordInput, Popover, Row } from "../../src/index.ts";

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  gap-3
  p-4
  bg-surface-1
`;

const Scroller = tiwi.scroll`
  h-[200px]
  shrink-0
`;

const Above = tiwi.view`
  h-[40px]
  shrink-0
`;

const Moved = tiwi.view`
  h-[30px]
  shrink-0
`;

const Below = tiwi.view`
  h-[600px]
  shrink-0
`;

const Box = tiwi(Column)`
  w-[240px]
`;

const Room = tiwi.view`
  h-[440px]
  shrink-0
`;

//
// Component.
//

const App: FC = () => {
  const [isHidden, setIsHidden] = useState(process.env.CAPTURES_HIDDEN === "1");
  const [isThere, setIsThere] = useState(true);
  const [isMoved, setIsMoved] = useState(false);
  const [isOpen, setIsOpen] = useState(false);
  const password = usePassword();
  const other = usePassword();

  return (
    <Window isHiddenFromCaptures={isHidden} onClose={() => process.exit(0)}>
      <Page testID="page">
        <Scroller testID="scroll">
          <Above />
          {isMoved ? <Moved /> : undefined}
          {isThere ? <PasswordInput testID="secret" label="Secret" password={password} /> : undefined}
          <Below />
        </Scroller>
        <Row>
          <Button testID="hide" onPress={() => setIsHidden(before => !before)}>Hide</Button>
          <Button testID="move" onPress={() => setIsMoved(before => !before)}>Move</Button>
          <Button testID="remove" onPress={() => setIsThere(false)}>Remove</Button>
          <Button testID="more" onPress={() => setIsOpen(true)}>More</Button>
        </Row>
        {isOpen ? (
          <Popover anchor="more" label="More" testID="popover" onClose={() => setIsOpen(false)}>
            <Box>
              {process.env.CAPTURES_TALL === "1" ? <Room /> : undefined}
              <PasswordInput testID="other" label="Other" password={other} />
            </Box>
          </Popover>
        ) : undefined}
      </Page>
    </Window>
  );
};

render(<App />);

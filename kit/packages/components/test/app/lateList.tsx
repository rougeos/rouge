// A list in a popup that the app scrolls on from a timer (T1543): the ask comes with no state
// change and no input, so nothing but the ask can have the popup draw it. A green block, then an
// orange one, which only the scroll brings into the list (test/long_menus.py, shell_menus.py).
import { useEffect, useRef, useState, type FC } from "react";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Popover } from "../../src/index.ts";

//
// Constants.
//

// Long enough that the popup has appeared and is still when the list is asked.
const WAIT_MS = 1500;
const SPEED = 400;

//
// Style.
//

const List = tiwi.scroll`
  w-[60px]
  h-[100px]
`;

const Green = tiwi.view`
  w-[60px]
  h-[120px]
  bg-[#00a040]
`;

const Orange = tiwi.view`
  w-[60px]
  h-[300px]
  bg-[#e08000]
`;

//
// Component.
//

const Scrolled: FC = () => {
  const list = useRef<HostNode>(null);

  useEffect(() => {
    const timer = setTimeout(() => list.current && native.fling(list.current, SPEED), WAIT_MS);
    return () => clearTimeout(timer);
  }, []);

  return (
    <List ref={list} scrollBar={false}>
      <Green />
      <Orange />
    </List>
  );
};

export const LateList: FC = () => {
  const [isOpen, setIsOpen] = useState(false);

  return (
    <>
      <Button testID="late" onPress={() => setIsOpen(true)}>Late</Button>
      {isOpen && (
        <Popover label="Late" anchor="late" testID="late-list" onClose={() => setIsOpen(false)}>
          <Scrolled />
        </Popover>
      )}
    </>
  );
};

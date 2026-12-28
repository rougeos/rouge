// The combined launcher under test (test/behaviour.py, combined_checks; T219): the panel in the
// middle of the screen with the everyday set (34 cells, two pages of 20, the Utilities group
// last), over a plain surface. Two readouts say what was opened and whether the launcher is open;
// a zero-size button (`test-reopen`) opens it again, which the checks press without a pointer.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { APP_SETS } from "../../app-grid/apps.ts";
import { CombinedLauncher } from "../../app-grid/combinedLauncher.tsx";

//
// Style.
//

const Stage = tiwi.view`
  relative
  w-full
  h-full
  bg-surface-1
`;

const Readout = tiwi.text`
  absolute
  start-2
  bottom-2
  text-xs
  text-secondary
`;

const Readout2 = tiwi(Readout)`
  bottom-6
`;

// A switch the test presses through the inspect interface: it takes no room.
const TestSwitch = tiwi.view`
  absolute
  start-0
  top-0
  size-0
`;

//
// Component.
//

const App: FC = () => {
  const [isOpen, setIsOpen] = useState(true);
  const [opened, setOpened] = useState("");
  const [count, setCount] = useState(0);

  return (
    <Stage>
      {isOpen ? (
        <CombinedLauncher
          key={count}
          set={APP_SETS.everyday}
          place="middle"
          fileDelayMs={0}
          isLive
          testID="cl"
          onOpen={(name, action) => {
            setOpened(`${name}|${action}`);
            setIsOpen(false);
          }}
          onClose={() => setIsOpen(false)}
        />
      ) : null}
      <Readout testID="out-cl-opened" role="status" aria-label={`out-cl-opened=${opened}`}>{`out-cl-opened=${opened}`}</Readout>
      <Readout2 testID="out-cl-open" role="status" aria-label={`out-cl-open=${isOpen}`}>{`out-cl-open=${isOpen}`}</Readout2>
      <TestSwitch
        role="button"
        aria-label="Open Again"
        testID="test-reopen"
        onPress={() => {
          setCount(c => c + 1);
          setIsOpen(true);
        }}
      />
    </Stage>
  );
};

render(<App />);

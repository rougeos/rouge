// The Messages prototype under test (test/behaviour.py): the window on its fixture database and
// fixed time, as the canvas gives them, driven with real pointer and keyboard input and read
// through the inspect interface. The other side answers after 1.5 s. A test-only control,
// pressed through the inspect interface, makes the window 40 points shorter and back, as a
// resize does (the thread follows the window's height).
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { setDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDbSync, toDate } from "@rouge-kit/canvas";
import { useState, type FC } from "react";
import { Messages } from "../../messages/messages.tsx";
import { FIXTURE, NOW } from "../../messages/fixture.ts";

const db = fixtureDbSync(FIXTURE);
setDb(db);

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

// A switch the test presses through the inspect interface: it takes no room.
const TestSwitch = tiwi.view`
  w-0
  h-0
`;

//
// Component.
//

const App: FC = () => {
  const [isShort, setShort] = useState(false);
  return (
    <Stage>
      <Messages width={976} height={isShort ? 536 : 576} replyAfterMs={1500} />
      <TestSwitch role="button" aria-label="Resize" onPress={() => setShort((s) => !s)} testID="test-resize" />
    </Stage>
  );
};

render(
  <StageContext.Provider value={{ now: toDate(NOW), db }}>
    <App />
  </StageContext.Provider>,
);

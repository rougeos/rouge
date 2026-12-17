// The Messages prototype under test (test/behaviour.py): the window on its fixture database and
// fixed time, as the canvas gives them, driven with real pointer and keyboard input and read
// through the inspect interface. The other side answers after 1.5 s. A test-only control,
// pressed through the inspect interface, makes the window 40 points shorter and back, as a
// resize does (the thread follows the window's height).
import { render } from "@rouge-kit/react";
import { setDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDbSync, toDate } from "@rouge-kit/canvas";
import { useState } from "react";
import { Messages } from "../../messages/Messages.tsx";
import { FIXTURE, NOW } from "../../messages/fixture.ts";

const db = fixtureDbSync(FIXTURE);
setDb(db);

function App() {
  const [short, setShort] = useState(false);
  return (
    <view className="flex w-full h-full p-3 bg-surface-3">
      <Messages width={976} height={short ? 536 : 576} replyAfterMs={1500} />
      <view role="button" aria-label="Resize" className="w-0 h-0" onPress={() => setShort((s) => !s)} testID="test-resize" />
    </view>
  );
}

render(
  <StageContext.Provider value={{ now: toDate(NOW), db }}>
    <App />
  </StageContext.Provider>,
);

// The desktop shell prototype under test (test/behaviour.py): the desktop on both apps' fixtures
// and the fixed time, as the canvas gives it. A zero-size button (`test-layout`) switches it to
// the other layout, which the checks press without a pointer.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { setDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDb, toDate } from "@rouge-kit/canvas";
import { Desktop, type DesktopLayout } from "../../desktop/desktop.tsx";
import { FIXTURE as FILES, NOW } from "../../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../../messages/fixture.ts";

//
// Style.
//

const Stage = tiwi.view`
  relative
  w-full
  h-full
`;

// A switch the test presses through the inspect interface: it takes no room.
const TestSwitch = tiwi.view`
  absolute
  left-0
  top-0
  size-0
`;

//
// Component.
//

const App: FC = () => {
  const [layout, setLayout] = useState<DesktopLayout>("bar-and-dock");
  return (
    <Stage>
      <Desktop key={layout} layout={layout} />
      <TestSwitch role="button" aria-label="Switch Layout" testID="test-layout"
        onPress={() => setLayout((l) => (l === "bar-and-dock" ? "taskbar" : "bar-and-dock"))} />
    </Stage>
  );
};

fixtureDb(`${FILES}\n${MESSAGES}`).then((db) => {
  setDb(db);
  render(
    <StageContext.Provider value={{ now: toDate(NOW), db }}>
      <App />
    </StageContext.Provider>,
  );
});

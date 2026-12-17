// The desktop shell prototype under test (test/behaviour.py): the desktop on both apps' fixtures
// and the fixed time, as the canvas gives it. A zero-size button (`test-layout`) switches it to
// the other layout, which the checks press without a pointer.
import { useState } from "react";
import { render } from "@rouge-kit/react";
import { setDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDb, toDate } from "@rouge-kit/canvas";
import { Desktop, type DesktopLayout } from "../../desktop/Desktop.tsx";
import { FIXTURE as FILES, NOW } from "../../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../../messages/fixture.ts";

function App() {
  const [layout, setLayout] = useState<DesktopLayout>("bar-and-dock");
  return (
    <view className="relative w-full h-full">
      <Desktop key={layout} layout={layout} />
      <view role="button" aria-label="Switch Layout" className="absolute left-0 top-0 size-0" testID="test-layout"
        onPress={() => setLayout((l) => (l === "bar-and-dock" ? "taskbar" : "bar-and-dock"))} />
    </view>
  );
}

fixtureDb(`${FILES}\n${MESSAGES}`).then((db) => {
  setDb(db);
  render(
    <StageContext.Provider value={{ now: toDate(NOW), db }}>
      <App />
    </StageContext.Provider>,
  );
});

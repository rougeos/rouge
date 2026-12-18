// The Materials desktop example under test (test/behaviour.py, `materials`): two windows that move
// by their title bars, on both apps' fixtures and the fixed time, as the canvas gives them. A
// zero-size button (`test-slow`) makes the app answer each move of a drag 40 ms late; with
// MAT_PLAIN_CHROME=1 the windows keep their opaque chrome (the drag bench's baseline); with
// MAT_FOLLOW=0 they move only through the app, as before T135 (docs/drags.md). `test-loose` leaves
// out the windows' declared limit below the menu bar, which the app still keeps (a disagreement).
import { useState } from "react";
import { render } from "@rouge-kit/react";
import { setDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDb, toDate } from "@rouge-kit/canvas";
import { MaterialsDesktop } from "../../materials/materialsDesktop.tsx";
import { FIXTURE as FILES, NOW } from "../../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../../messages/fixture.ts";

function App() {
  const [slow, setSlow] = useState(false);
  const [loose, setLoose] = useState(false);
  return (
    <view className="relative w-full h-full">
      <MaterialsDesktop answerMs={slow ? 40 : 0} hasPlainChrome={process.env.MAT_PLAIN_CHROME === "1"} shouldFollow={process.env.MAT_FOLLOW !== "0"} hasFollowLimits={!loose} />
      <view role="button" aria-label="Loose Follow" className="absolute left-0 top-0 size-0" testID="test-loose" onPress={() => setLoose((s) => !s)} />
      <view role="button" aria-label="Slow Answers" className="absolute left-0 top-0 size-0" testID="test-slow" onPress={() => setSlow((s) => !s)} />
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

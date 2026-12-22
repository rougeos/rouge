// The Materials desktop example under test (test/behaviour.py, `materials`): two windows that move
// by their title bars, on both apps' fixtures and the fixed time, as the canvas gives them. A
// zero-size button (`test-slow`) makes the app answer each move of a drag 40 ms late; with
// MAT_PLAIN_CHROME=1 the windows keep their opaque chrome (the drag bench's baseline), and
// MAT_CHROME names the window material otherwise (desktop.ts's choices; A when unset); with
// MAT_FOLLOW=0 they move only through the app, as before T135 (docs/drags.md). `test-loose` leaves
// out the windows' declared limit below the menu bar, which the app still keeps (a disagreement).
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { setDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDb, toDate } from "@rouge-kit/canvas";
import { MaterialsDesktop } from "../../materials/materialsDesktop.tsx";
import { CHROME_CHOICES, type ChromeChoice } from "../../materials/desktop.ts";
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

const CHROME = CHROME_CHOICES.find((c) => c.value === process.env.MAT_CHROME)?.value ?? ("a" as ChromeChoice);

const App: FC = () => {
  const [isSlow, setSlow] = useState(false);
  const [isLoose, setLoose] = useState(false);
  return (
    <Stage>
      <MaterialsDesktop initialChrome={CHROME} answerMs={isSlow ? 40 : 0} hasPlainChrome={process.env.MAT_PLAIN_CHROME === "1"} shouldFollow={process.env.MAT_FOLLOW !== "0"} hasFollowLimits={!isLoose} />
      <TestSwitch role="button" aria-label="Loose Follow" testID="test-loose" onPress={() => setLoose((s) => !s)} />
      <TestSwitch role="button" aria-label="Slow Answers" testID="test-slow" onPress={() => setSlow((s) => !s)} />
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

// The screen corners to try (T133, materials/cornersDesktop.tsx) under test (test/behaviour.py,
// `corners`): the Materials desktop with its switches, as the canvas's entry shows it, on both
// apps' fixtures and the fixed time.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { setDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDb, toDate } from "@rouge-kit/canvas";
import type { BarFit, CornerChoice } from "../../desktop/screen-corners.ts";
import type { CornerScene } from "../../materials/corners.ts";
import { CornersDesktop } from "../../materials/cornersDesktop.tsx";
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

//
// Component.
//

const App: FC = () => {
  const [corner, setCorner] = useState<CornerChoice>("square");
  const [fit, setFit] = useState<BarFit>("clear");
  const [scene, setScene] = useState<CornerScene>("free");
  return (
    <Stage>
      <CornersDesktop corner={corner} fit={fit} scene={scene} onCorner={setCorner} onFit={setFit} onScene={setScene} />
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

// The dock's design round (T780) in a window of its own, for the trial drive (test/dock.py): the live
// entry, on both apps' fixtures and the fixed time, as the canvas gives them.
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { setDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDb, toDate } from "@rouge-kit/canvas";
import { DockChoose } from "../../dock/dockChoose.tsx";
import { FIXTURE as FILES, NOW } from "../../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../../messages/fixture.ts";

//
// Style.
//

const Stage = tiwi.view`
  w-full
  h-full
  p-6
`;

fixtureDb(`${FILES}\n${MESSAGES}`).then(db => {
  setDb(db);
  render(
    <StageContext.Provider value={{ now: toDate(NOW), db }}>
      <Stage><DockChoose /></Stage>
    </StageContext.Provider>,
  );
});

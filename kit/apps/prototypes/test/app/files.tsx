// The Files prototype under test (test/behaviour.py): the window with both bottom bars, on its
// fixture database and fixed time, as the canvas gives them, driven with real pointer and
// keyboard input and read through the inspect interface.
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { setDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDb, toDate } from "@rouge-kit/canvas";
import { Files } from "../../files/files.tsx";
import { FIXTURE, NOW } from "../../files/fixture.ts";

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

fixtureDb(FIXTURE).then((db) => {
  setDb(db);
  render(
    <StageContext.Provider value={{ now: toDate(NOW), db }}>
      <Stage>
        <Files bars="both" width={976} height={576} />
      </Stage>
    </StageContext.Provider>,
  );
});

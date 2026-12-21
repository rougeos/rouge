// The Files prototype as a window of its own (T304), for an image without the canvas: the same
// component as the canvas's entries (files.tsx), in the app's own window rather than a drawn frame,
// over the same fixture disk and fixed time as the canvas gives them (fixture.ts). Nothing is
// written anywhere: New Folder changes the in-memory fixture, which is gone when the window closes.
import { render } from "@rouge-kit/react";
import { setDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDbSync, toDate } from "@rouge-kit/canvas";
import { Files } from "./files.tsx";
import { FIXTURE, NOW } from "./fixture.ts";

const db = fixtureDbSync(FIXTURE);
setDb(db);

render(
  <StageContext.Provider value={{ now: toDate(NOW), db }}>
    <Files isAppWindow />
  </StageContext.Provider>,
);

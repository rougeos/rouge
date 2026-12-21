// The Messages prototype as a window of its own (T304), for an image without the canvas: the same
// component as the canvas's entries (messages.tsx), in the app's own window rather than a drawn
// frame, over the same fixture database and time as the canvas gives them (fixture.ts): the clock
// starts at the fixture's "now" and runs on, and the other side answers each message with a canned
// reply. Nothing is sent anywhere; what is written is gone when the window closes.
import { render } from "@rouge-kit/react";
import { setDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDbSync, toDate } from "@rouge-kit/canvas";
import { Messages } from "./messages.tsx";
import { FIXTURE, NOW } from "./fixture.ts";

const db = fixtureDbSync(FIXTURE);
setDb(db);

render(
  <StageContext.Provider value={{ now: toDate(NOW), db }}>
    <Messages isAppWindow />
  </StageContext.Provider>,
);

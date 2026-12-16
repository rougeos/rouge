// The Messages prototype under test (test/behaviour.py): the window on its fixture database and
// fixed time, as the canvas gives them, driven with real pointer and keyboard input and read
// through the inspect interface. The other side answers after 1.5 s.
import { render } from "@rouge-kit/react";
import { setDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDbSync, toDate } from "@rouge-kit/canvas";
import { Messages } from "../../messages/Messages.tsx";
import { FIXTURE, NOW } from "../../messages/fixture.ts";

const db = fixtureDbSync(FIXTURE);
setDb(db);
render(
  <StageContext.Provider value={{ now: toDate(NOW), db }}>
    <view className="flex w-full h-full p-3 bg-surface-3">
      <Messages width={976} height={576} replyAfterMs={1500} />
    </view>
  </StageContext.Provider>,
);

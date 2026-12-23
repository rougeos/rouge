// Signing in and locking again under test (test/lock_screen.py, lock_move_checks; T310): the
// canvas's live entry itself, "Lock screen (compare)", on its fixtures and its fixed time, since
// what is checked is how the entry hands over between the lock screen and the desktop.
import { render } from "@rouge-kit/react";
import { setDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDbSync, toDate } from "@rouge-kit/canvas";
import { LockScreenCompare } from "../../lock-screen/lockScreen.canvas.tsx";

const db = fixtureDbSync(LockScreenCompare.db!);
setDb(db);

render(
  <StageContext.Provider value={{ now: toDate(LockScreenCompare.now), db }}>
    {LockScreenCompare.render()}
  </StageContext.Provider>,
);

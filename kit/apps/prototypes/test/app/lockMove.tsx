// Signing in and locking again under test (test/lock_screen.py, lock_move_checks; T310): the
// canvas's live entry itself, "Lock screen (compare)", on its fixtures and its fixed time, since
// what is checked is how the entry hands over between the lock screen and the desktop. Two
// zero-size buttons hold a sign-in half way and let it go on, by the entry's own knob: the test
// locks while the sign-in moves, and on a slow machine the desktop's first frame outlasts the move.
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { setDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDbSync, setKnobs, toDate } from "@rouge-kit/canvas";
import { LockScreenCompare } from "../../lock-screen/lockScreen.canvas.tsx";

//
// Style.
//

// A switch the test presses through the inspect interface: it takes no room.
const TestSwitch = tiwi.view`
  absolute
  left-0
  top-0
  size-0
`;

const db = fixtureDbSync(LockScreenCompare.db!);
setDb(db);

render(
  <StageContext.Provider value={{ now: toDate(LockScreenCompare.now), db }}>
    {LockScreenCompare.render()}
    <TestSwitch role="button" aria-label="Hold the Sign-In" focusable={false} testID="test-hold" onPress={() => setKnobs({ holdAt: "0.5" })} />
    <TestSwitch role="button" aria-label="Let the Sign-In Go On" focusable={false} testID="test-let-go" onPress={() => setKnobs({ holdAt: "off" })} />
  </StageContext.Provider>,
);

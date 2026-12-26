// Signing in and locking again under test (test/lock_screen.py, lock_move_checks; T310): the
// canvas's live entry itself, "Lock screen (compare)", on its fixtures and its fixed time, since
// what is checked is how the entry hands over between the lock screen and the desktop.
//
// A zero-size button (`test-hold`) holds the end of the next sign-in, so that the test can lock
// before it on any machine: without a GPU the move's frames take so long that a press always comes
// after the 1.15 s. The entry ends a sign-in with a timer of that length, and the timer is given a
// minute, once. The button's name says when it was, so that the test knows that it held.
import { useEffect, useRef, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { setDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDbSync, toDate } from "@rouge-kit/canvas";
import { LockScreenCompare } from "../../lock-screen/lockScreen.canvas.tsx";

//
// Constants.
//

/** The entry's settled sign-in, 1 s, and the 150 ms it waits after it. */
const SIGN_IN_MS = 1150;
const HELD_MS = 60_000;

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

//
// Component.
//

const HoldSignIn: FC = () => {
  const [name, setName] = useState("Hold the Sign-In");
  const isAsked = useRef(false);

  useEffect(() => {
    const real = globalThis.setTimeout;
    const held = (run: () => void, ms?: number, ...rest: unknown[]) => {
      if (!isAsked.current || ms !== SIGN_IN_MS) return real(run, ms, ...rest);
      isAsked.current = false;
      setName("Sign-In Held");
      return real(run, HELD_MS);
    };
    globalThis.setTimeout = held as typeof setTimeout;
    return () => { globalThis.setTimeout = real; };
  }, []);

  const ask = () => {
    isAsked.current = true;
    setName("Hold the Sign-In");
  };

  return <TestSwitch role="button" aria-label={name} focusable={false} testID="test-hold" onPress={ask} />;
};

const db = fixtureDbSync(LockScreenCompare.db!);
setDb(db);

render(
  <StageContext.Provider value={{ now: toDate(LockScreenCompare.now), db }}>
    {LockScreenCompare.render()}
    <HoldSignIn />
  </StageContext.Provider>,
);

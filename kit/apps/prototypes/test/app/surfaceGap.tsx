// What one part of the desktop's program does to another's animation under test
// (test/surface_gap.py; T808): the parts share one thread, so one that takes long to draw holds up
// the rest. The surfaces named in GAP_PARTS are mounted, the others belong to a program of their
// own, and the file GAP_STATE, read every 50 ms, says what is open:
//   bar       a bar along the top with a mark that turns without end
//   launcher  the quick launcher (`"launcher"` in `open`), with the keyboard while it is shown
//   lock      the lock screen, over everything (`"lock"` in `open`), as large as `size`
import { readFileSync } from "node:fs";
import { useEffect, useState, type FC } from "react";
import { render, ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { LauncherPanel } from "../../launcher/launcherPanel.tsx";
import { useLauncher } from "../../launcher/useLauncher.ts";
import { LockScreen } from "../../lock-screen/lockScreen.tsx";
import { usersOf } from "../../lock-screen/users.ts";

//
// Constants.
//

const PARTS = (process.env.GAP_PARTS ?? "").split(",");
const STATE = process.env.GAP_STATE ?? "";
const PEOPLE = usersOf(3);

interface State {
  readonly open: readonly string[];
  readonly size: readonly [number, number];
}

//
// Style.
//

const Bar = tiwi.view`
  w-full
  h-[28px]
  flex-row
  items-center
  px-4
  bg-black
`;

const Mark = tiwi.view`
  size-4
  bg-white
  animate-spin
`;

//
// Component.
//

const nothing = () => {};

const readState = (before: State): State => {
  try {
    const now = JSON.parse(readFileSync(STATE, "utf8")) as State;
    return JSON.stringify(now) === JSON.stringify(before) ? before : now;
  } catch {
    // Not written yet.
    return before;
  }
};

const Launcher: FC = () => {
  const l = useLauncher({ emptyShows: "nothing", fileDelayMs: 0, onOpen: nothing, onClose: nothing });

  return (
    <ShellSurface name="launcher" level="aboveAll" edge="top" align="center" offset={180} keyboard="whileShown">
      <LauncherPanel
        design="center"
        text={l.text}
        answer={l.answer}
        selectedId={l.selectedId}
        shouldAutoFocus
        testID="launcher"
        onChangeText={l.setText}
        onKey={l.onKey}
        onPress={l.openRow}
      />
    </ShellSurface>
  );
};

const App: FC = () => {
  const [state, setState] = useState(() => readState({ open: [], size: [0, 0] }));
  useEffect(() => {
    const timer = setInterval(() => setState(readState), 50);
    return () => clearInterval(timer);
  }, []);
  const [w, h] = state.size;
  const isOpen = (part: string) => PARTS.includes(part) && state.open.includes(part);

  return (
    <>
      {PARTS.includes("bar") && (
        <ShellSurface name="bar" level="aboveWindows" edge="top" isSpaceReserved thickness={28}>
          <Bar>
            <Mark />
          </Bar>
        </ShellSurface>
      )}
      {isOpen("launcher") && <Launcher />}
      {isOpen("lock") && (
        <ShellSurface name="lock" level="aboveAll" keyboard="whileShown">
          <LockScreen design="a" users={PEOPLE} w={w} h={h} background="gold" color={undefined} speed={1} density="medium" isFrozen={false} cornerRadius={0} initialChosen={0} />
        </ShellSurface>
      )}
    </>
  );
};

render(<App />);

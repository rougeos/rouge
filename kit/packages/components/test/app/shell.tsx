// Shell surfaces (test/shell.py; docs/shell-surfaces.md). One bundle, chosen by SHELL_TEST_MODE:
//   window      an ordinary window: a field (sh-field), where Return copies "from a window" (and sh-copied
//               says whether the clipboard took it), and a button that counts presses
//               (sh-press, its label "pressed N"), to sit under the surfaces; with SHELL_TEST_START
//               (see launcher) the button also starts that program, as any app starts another
//   background  a surface filling the display under everything, solid #20c040
//   bar         a top bar that reserves its thickness, SHELL_TEST_BAR_HEIGHT points (28 by default),
//               read again from the file SHELL_TEST_STATE (`{"barHeight": N}`); its content is as
//               tall, or `{"contentHeight": N}` (T390). With SHELL_TEST_UNDECLARED=1 it declares no
//               thickness, and is not shown. `{"ends": "error"}` ends the app's thread with an
//               error thrown from a timer, `{"ends": "exit"}` with `process.exit(3)` (T809)
//   overlay     a surface filling the display above everything, pointer="none", that draws a
//               200 by 200 square (#2040c0) at its center
//   panel       a panel above everything with keyboard="whileShown" and a field that prints what is
//               typed in it ("shell-typed: TEXT" on standard error); unmounted when the state file
//               says `{"panel": false}`
//   regions     a top surface 300 high that reserves its first 28 points (reservedThickness) and
//               takes the pointer by regions (T555): a strip 28 high along the top, which takes the
//               pointer and counts presses (sr-bar, its label "pressed N"), and a box 120 by 60
//               under it that draws but does not (sr-free, #2040c0); the rest is transparent
//   inspect     a top bar 40 high (#c02040) whose content the inspect interface reads (T543): a text
//               (si-clock, "12:34"), a button that counts presses (si-press, its label "pressed N"),
//               and from the first press a square that fades in over 3 s (si-fader) and one with
//               no motion (si-plain-N), both mounted again at each press
//   launcher    a top bar 40 high that never takes the keyboard and starts a program (T511), the
//               one SHELL_TEST_START gives as JSON (`file`, `args`, `cwd`, `env`): a button that
//               passes on what lets it come forward for the press (sl-open, 80 wide from 16), and
//               one that starts it without (sl-bare, from 112). And one that starts an installed app
//               as the dock does, by its id, with startApp (sl-app, from 208): the id is what the file
//               SHELL_TEST_APP holds, and what became of it is a line on standard error
//               ("shell-started: JSON")
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { useEffect, useState, type FC } from "react";
import { startApp } from "@rouge-kit/apps";
import { launchEnvironment, native, render, ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const MODE = process.env.SHELL_TEST_MODE ?? "window";
const STATE = process.env.SHELL_TEST_STATE;
const UNDECLARED = process.env.SHELL_TEST_UNDECLARED === "1";

//
// Style.
//

const Fill = tiwi.view`
  w-full
  h-full
  bg-[#20c040]
`;

const Bar = tiwi.view`
  w-full
  bg-[#c02040]
`;

const Centered = tiwi.view`
  w-full
  h-full
  items-center
  justify-center
`;

const Square = tiwi.view`
  w-[200px]
  h-[200px]
  bg-[#2040c0]
`;

const Panel = tiwi.view`
  w-[320px]
  p-4
  bg-[#e0e0e0]
`;

const Page = tiwi.view`
  w-full
  h-full
  p-4
  gap-4
  bg-white
`;

const Field = tiwi.input`
  h-[28px]
  border
`;

const Button = tiwi.view`
  h-[40px]
  w-[200px]
  bg-[#c0c0c0]
`;

const InspectRow = tiwi.view`
  w-full
  h-[40px]
  flex-row
  items-center
  gap-4
  px-4
  bg-[#c02040]
`;

const Clock = tiwi.text`
  text-white
`;

const SmallButton = tiwi.view`
  h-[28px]
  w-[80px]
  bg-[#c0c0c0]
`;

const RegionStrip = tiwi.view`
  w-full
  h-[28px]
  bg-[#c02040]
`;

const FreeBox = tiwi.view`
  w-[120px]
  h-[60px]
  bg-[#2040c0]
`;

// A fade long enough that a check reads the surface while it plays.
const Fader = tiwi.view`
  size-6
  bg-white
  enter-fade
  duration-3000
  ease-linear
`;

// No motion asked for: there at once, and gone at once.
const Plain = tiwi.view`
  size-6
  bg-white
`;

//
// Component.
//

/** The state file's contents, read again every 100 ms. */
function useTestState(): Record<string, unknown> {
  const [state, setState] = useState<Record<string, unknown>>({});
  useEffect(() => {
    if (!STATE) return;
    const read = async () => {
      const { readFile } = await import("node:fs/promises");
      try {
        const text = await readFile(STATE, "utf8");
        setState(s => (JSON.stringify(s) === text.trim() ? s : JSON.parse(text)));
      } catch {
        // Not written yet.
      }
    };
    const timer = setInterval(read, 100);
    return () => clearInterval(timer);
  }, []);
  return state;
}

const start = (env: Readonly<Record<string, string>>) => {
  const program = JSON.parse(process.env.SHELL_TEST_START ?? "{}");
  spawn(program.file, program.args, { cwd: program.cwd, env: { ...program.env, ...env }, stdio: "ignore" });
};

/** Ends the app's thread, in the way the state file names. */
function useThreadEnd(ends: unknown) {
  useEffect(() => {
    if (ends === "exit") process.exit(3);
    if (ends === "error") setTimeout(() => { throw new Error("on purpose"); }, 0);
  }, [ends]);
}

const WindowPage: FC = () => {
  const [count, setCount] = useState(0);
  const [isTaken, setIsTaken] = useState<boolean>();
  const press = () => {
    setCount(c => c + 1);
    if (process.env.SHELL_TEST_START) start({});
  };

  return (
    <Page>
      {/* Return puts a text on the clipboard, for the launcher's check of `native.copy`. */}
      <Field testID="sh-field" keys={["Enter"]} onKeyDown={() => void native.copy("from a window").then(setIsTaken)} />
      <Button testID="sh-press" role="button" aria-label={`pressed ${count}`} onPress={press} />
      {/* Last: the button above has its place under the surfaces (menubar.py, shell.py). */}
      <Clock role="status" testID="sh-copied">{String(isTaken)}</Clock>
    </Page>
  );
};

const InspectBar: FC = () => {
  const [count, setCount] = useState(0);

  return (
    <ShellSurface name="inspect-bar" level="aboveWindows" edge="top" thickness={40}>
      <InspectRow>
        <Clock testID="si-clock">12:34</Clock>
        <SmallButton testID="si-press" role="button" aria-label={`pressed ${count}`} onPress={() => setCount(c => c + 1)} />
        {count > 0 && <Fader key={count} testID="si-fader" />}
        {count > 0 && <Plain key={`plain-${count}`} testID={`si-plain-${count}`} />}
      </InspectRow>
    </ShellSurface>
  );
};

const RegionsBar: FC = () => {
  const [count, setCount] = useState(0);

  return (
    <ShellSurface name="regions-bar" level="aboveWindows" edge="top" isSpaceReserved thickness={300} reservedThickness={28} pointer="regions">
      <RegionStrip testID="sr-bar" role="button" aria-label={`pressed ${count}`} onPress={() => setCount(c => c + 1)} takesPointer />
      <FreeBox testID="sr-free" />
    </ShellSurface>
  );
};

const startNamed = async () => {
  const result = await startApp(readFileSync(process.env.SHELL_TEST_APP ?? "", "utf8"));
  console.error(`shell-started: ${JSON.stringify(result)}`);
};

const LauncherBar: FC = () => (
  <ShellSurface name="launcher-bar" level="aboveWindows" edge="top" isSpaceReserved thickness={40} keyboard="never">
    <InspectRow>
      <SmallButton testID="sl-open" role="button" aria-label="open" onPress={async () => start(await launchEnvironment())} />
      <SmallButton testID="sl-bare" role="button" aria-label="bare" onPress={() => start({})} />
      <SmallButton testID="sl-app" role="button" aria-label="app" onPress={startNamed} />
    </InspectRow>
  </ShellSurface>
);

const App: FC = () => {
  const state = useTestState();
  const barHeight = Number(state.barHeight ?? process.env.SHELL_TEST_BAR_HEIGHT ?? 28);
  const contentHeight = Number(state.contentHeight ?? barHeight);
  useThreadEnd(state.ends);

  switch (MODE) {
    case "background":
      return (
        <ShellSurface name="background" level="background">
          <Fill />
        </ShellSurface>
      );
    case "bar":
      return (
        <ShellSurface name="menu-bar" level="aboveWindows" edge="top" isSpaceReserved thickness={UNDECLARED ? undefined : barHeight}>
          <Bar style={{ h: contentHeight }} />
        </ShellSurface>
      );
    case "overlay":
      return (
        <ShellSurface name="overlay" level="aboveAll" pointer="none">
          <Centered>
            <Square />
          </Centered>
        </ShellSurface>
      );
    case "panel":
      return state.panel === false ? null : (
        <ShellSurface name="panel" level="aboveAll" edge="top" align="center" offset={100} keyboard="whileShown">
          <Panel>
            <Field autoFocus onChangeText={text => console.error(`shell-typed: ${text}`)} />
          </Panel>
        </ShellSurface>
      );
    case "inspect":
      return <InspectBar />;
    case "regions":
      return <RegionsBar />;
    case "launcher":
      return <LauncherBar />;
    default:
      return <WindowPage />;
  }
};

render(<App />);

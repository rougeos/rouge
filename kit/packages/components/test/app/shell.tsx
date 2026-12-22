// Shell surfaces (test/shell.py; docs/shell-surfaces.md). One bundle, chosen by SHELL_TEST_MODE:
//   window      an ordinary window: a field (sh-field) and a button that counts presses
//               (sh-press, its label "pressed N"), to sit under the surfaces
//   background  a surface filling the display under everything, solid #20c040
//   bar         a top bar that reserves its thickness, SHELL_TEST_BAR_HEIGHT points (28 by default),
//               read again from the file SHELL_TEST_STATE (`{"barHeight": N}`); its content is as
//               tall, or `{"contentHeight": N}` (T390). With SHELL_TEST_UNDECLARED=1 it declares no
//               thickness, and is not shown
//   overlay     a surface filling the display above everything, pointer="none", that draws a
//               200 by 200 square (#2040c0) at its center
//   panel       a panel above everything with keyboard="whileShown" and a field that prints what is
//               typed in it ("shell-typed: TEXT" on standard error); unmounted when the state file
//               says `{"panel": false}`
import { useEffect, useState, type FC } from "react";
import { render, ShellSurface } from "@rouge-kit/react";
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

const WindowPage: FC = () => {
  const [count, setCount] = useState(0);

  return (
    <Page>
      <Field testID="sh-field" />
      <Button testID="sh-press" role="button" aria-label={`pressed ${count}`} onPress={() => setCount(c => c + 1)} />
    </Page>
  );
};

const App: FC = () => {
  const state = useTestState();
  const barHeight = Number(state.barHeight ?? process.env.SHELL_TEST_BAR_HEIGHT ?? 28);
  const contentHeight = Number(state.contentHeight ?? barHeight);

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
    default:
      return <WindowPage />;
  }
};

render(<App />);

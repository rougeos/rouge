// Several shell surfaces of one program (test/several_surfaces.py; docs/shell-surfaces.md, T808).
// Which are mounted, and how, is read every 50 ms from the file SEVERAL_STATE, a State below:
//   background  the display's size, under everything, solid #20c040
//   bar         along the top, 28 high, which it reserves (#c02040): a button that counts presses
//               (bar-press, "pressed N"), and with `isSpinning` a mark that turns without end
//   dock        300 by 60 at the bottom's middle, 8 from it (#c0a020), with a field (dock-field);
//               and words for a screen reader; these, its `name`, `keyboard` and `display` are the state's
//   panel       320 wide, 100 under the bar's space in the middle, over everything, with the
//               keyboard while it is shown: a field that takes it (panel-field), and `boxes` boxes
//               that change color with each `round`
//   overlay     the display's size, over everything, that no press stops at: a 200 by 200 square
//               at its center (#2040c0)
//   second      another surface named as the bar is
// `menus` opens a menu in the dock, in the panel or in both: a black square drawn in the surface
// itself, which fades for a second once it is closed. Each number is another menu (dock-menu-1).
// Each says on standard error the keys it hears and the scale it is told: "several: NAME key K".
import { readFileSync } from "node:fs";
import { useContext, useEffect, useState, type FC } from "react";
import { addKeyListener, render, ShellSurface, SurfaceContext, useDisplayScale, type ShellSurfaceProps } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const STATE = process.env.SEVERAL_STATE ?? "";
const COLORS = ["#d04040", "#40a0d0", "#40d080", "#d0a040"];

type Piece = "background" | "bar" | "dock" | "panel" | "overlay" | "second";

interface State {
  readonly mounted: readonly Piece[];
  /** Changed: the bar's element goes and another comes, in one update. */
  readonly barKey?: number;
  readonly isSpinning?: boolean;
  readonly dockName?: string;
  readonly dockKeyboard?: ShellSurfaceProps["keyboard"];
  readonly dockDisplay?: string;
  readonly dockWords?: string;
  readonly boxes?: number;
  readonly round?: number;
  readonly menus?: { readonly dock?: number; readonly panel?: number };
}

//
// Style.
//

const Background = tiwi.view`
  w-full
  h-full
  bg-[#20c040]
`;

const Bar = tiwi.view`
  w-full
  h-[28px]
  flex-row
  items-center
  gap-4
  bg-[#c02040]
`;

const Button = tiwi.view`
  h-[28px]
  w-[80px]
  bg-[#c0c0c0]
`;

const Mark = tiwi.view`
  size-4
  bg-white
  animate-spin
`;

const Dock = tiwi.view`
  w-[300px]
  h-[60px]
  p-4
  bg-[#c0a020]
`;

const Words = tiwi.view`
  absolute
  w-px
  h-px
`;

const Panel = tiwi.view`
  w-[320px]
  p-4
  gap-2
  bg-[#e0e0e0]
`;

const Boxes = tiwi.view`
  w-full
  flex-row
  flex-wrap
`;

const Box = tiwi.view`
  size-2
`;

const Field = tiwi.input`
  h-[28px]
  border
`;

const Menu = tiwi.view`
  size-5
  bg-black
  exit-fade
  duration-1000
  ease-linear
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

//
// Component.
//

const say = (what: string) => console.error(`several: ${what}`);

const readState = (before: State): State => {
  try {
    const text = readFileSync(STATE, "utf8");
    return JSON.stringify(before) === JSON.stringify(JSON.parse(text)) ? before : (JSON.parse(text) as State);
  } catch {
    // Not written yet.
    return before;
  }
};

/** Says the keys its surface hears and the scale it is told. */
const Told: FC<{ readonly of: string }> = props => {
  const { of } = props;
  const surface = useContext(SurfaceContext);
  const scale = useDisplayScale();
  useEffect(() => addKeyListener(e => say(`${of} key ${e.key}`), surface), [of, surface]);
  useEffect(() => say(`${of} scale ${scale}`), [of, scale]);
  return null;
};

const BarSurface: FC<{ readonly isSpinning: boolean }> = props => {
  const { isSpinning } = props;
  const [count, setCount] = useState(0);

  return (
    <ShellSurface name="bar" level="aboveWindows" edge="top" isSpaceReserved thickness={28}>
      <Told of="bar" />
      <Bar>
        <Button testID="bar-press" role="button" aria-label={`pressed ${count}`} onPress={() => setCount(c => c + 1)} />
        {isSpinning && <Mark />}
      </Bar>
    </ShellSurface>
  );
};

const App: FC = () => {
  const [state, setState] = useState(() => readState({ mounted: ["background", "bar"] }));
  useEffect(() => {
    const timer = setInterval(() => setState(readState), 50);
    return () => clearInterval(timer);
  }, []);
  const { mounted, barKey = 0, isSpinning = false, dockName = "dock", dockKeyboard = "onPress", dockDisplay, dockWords = "The dock is here", boxes = 0, round = 0, menus = {} } = state;
  const has = (piece: Piece) => mounted.includes(piece);

  return (
    <>
      {has("background") && (
        <ShellSurface name="background" level="background">
          <Told of="background" />
          <Background />
        </ShellSurface>
      )}
      {has("bar") && <BarSurface key={barKey} isSpinning={isSpinning} />}
      {has("dock") && (
        <ShellSurface name={dockName} level="aboveWindows" edge="bottom" align="center" offset={8} keyboard={dockKeyboard} display={dockDisplay} onClose={() => say("dock closed")}>
          <Told of="dock" />
          <Words role="status" aria-label={dockWords} />
          <Dock>
            <Field testID="dock-field" />
            {menus.dock !== undefined && <Menu key={menus.dock} testID={`dock-menu-${menus.dock}`} role="menu" aria-label="Dock" overlay={{}} />}
          </Dock>
        </ShellSurface>
      )}
      {has("panel") && (
        <ShellSurface name="panel" level="aboveAll" edge="top" align="center" offset={100} keyboard="whileShown">
          <Told of="panel" />
          <Panel>
            <Field testID="panel-field" autoFocus />
            {menus.panel !== undefined && <Menu key={menus.panel} testID={`panel-menu-${menus.panel}`} role="menu" aria-label="Panel" overlay={{}} />}
            <Boxes>
              {Array.from({ length: boxes }, (_, i) => (
                <Box key={i} style={{ fill: COLORS[(i + round) % COLORS.length] }} />
              ))}
            </Boxes>
          </Panel>
        </ShellSurface>
      )}
      {has("overlay") && (
        <ShellSurface name="overlay" level="aboveAll" pointer="none">
          <Centered>
            <Square />
          </Centered>
        </ShellSurface>
      )}
      {has("second") && (
        <ShellSurface name="bar" level="aboveAll" edge="bottom" thickness={90}>
          <Background />
        </ShellSurface>
      )}
    </>
  );
};

render(<App />);

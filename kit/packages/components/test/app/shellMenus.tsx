// Menus out of a bar of the shell (test/shell_menus.py; T879): a top bar 28 points tall that never
// takes the keyboard, with a menu bar of two titles, two menus of their own (one with a submenu and
// a disabled row) and one of 60 items; and a dock, the same
// program's other surface, with a menu too (T808). Each row picked is said on standard error
// ("shell-menus: picked=VALUE"). The file SHELL_TEST_STATE, read again every 100 ms, takes the bar
// (`{"isShown": false}`) or the dock (`{"isDockShown": false}`) away, with whatever menu is open in
// it, and brings it back.
import { useEffect, useState, type FC } from "react";
import { render, ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Menu, MenuBar, Row, usePressable, type MenuEntry } from "../../src/index.ts";

//
// Constants.
//

const STATE = process.env.SHELL_TEST_STATE;
// Rows of one height each, so that the check knows where each one is.
const FILE: MenuEntry[] = [
  { value: "file-one", label: "One" },
  { value: "file-two", label: "Two" },
  { value: "file-three", label: "Three" },
];
const EDIT: MenuEntry[] = [
  { value: "edit-one", label: "One of Edit" },
  { value: "edit-two", label: "Two of Edit" },
  { value: "edit-three", label: "Three of Edit" },
];
const STATUS: MenuEntry[] = [
  { value: "status-one", label: "One of Status" },
  { value: "status-two", label: "Two of Status" },
  { value: "status-three", label: "Three of Status" },
];
const MORE: MenuEntry[] = [
  { value: "more-one", label: "One of More" },
  { value: "more-sub", label: "Sub of More", submenu: [{ value: "more-inner-one", label: "Inner one" }, { value: "more-inner-two", label: "Inner two" }] },
  { value: "more-off", label: "Off", isDisabled: true },
];
const DOCK: MenuEntry[] = [
  { value: "dock-one", label: "One of Dock" },
  { value: "dock-two", label: "Two of Dock" },
  { value: "dock-three", label: "Three of Dock" },
];
const MENUS = [{ title: "File", entries: FILE }, { title: "Edit", entries: EDIT }];
// Longer than the screen leaves it, in a menu bar of its own so that Right and Left in the one above
// stay what they are.
const LONG = [{ title: "Long", entries: Array.from({ length: 60 }, (_, i) => ({ value: `long-${i + 1}`, label: `Item ${i + 1}` })) }];

//
// Props.
//

interface TitleProps {
  readonly label: string;
}

interface Shown {
  readonly isShown: boolean;
  readonly isDockShown: boolean;
}

//
// Style.
//

const Bar = tiwi(Row)`
  w-full
  h-[28px]
  gap-4
  px-4
  bg-[#c02040]
`;

const Dock = tiwi(Row)`
  w-[200px]
  h-[28px]
  justify-center
  bg-[#2040c0]
`;

const TitleBox = tiwi.view`
  h-[28px]
  w-[80px]
  bg-[#c0c0c0]
`;

//
// Component.
//

const say = (what: string) => console.error(`shell-menus: ${what}`);

/** What is shown, as the state file says. */
function useShown(): Shown {
  const [isShown, setIsShown] = useState(true);
  const [isDockShown, setIsDockShown] = useState(true);
  useEffect(() => {
    if (!STATE) return;
    const read = async () => {
      const { readFile } = await import("node:fs/promises");
      try {
        const state = JSON.parse(await readFile(STATE, "utf8"));
        setIsShown(state.isShown !== false);
        setIsDockShown(state.isDockShown !== false);
      } catch {
        // Not written yet.
      }
    };
    const timer = setInterval(read, 100);
    return () => clearInterval(timer);
  }, []);
  return { isShown, isDockShown };
}

const Title: FC<TitleProps> = props => {
  const { label } = props;
  const host = usePressable({ label });

  return <TitleBox {...host} />;
};

const App: FC = () => {
  const { isShown, isDockShown } = useShown();
  const pick = (value: string) => say(`picked=${value}`);

  return (
    <>
      {isShown && (
        <ShellSurface name="menus-bar" level="aboveWindows" edge="top" isSpaceReserved thickness={28} keyboard="never">
          <Bar>
            <MenuBar menus={MENUS} testID="bar" title={menu => <Title label={String(menu.title)} />} onAction={pick} />
            <Menu label="Status" entries={STATUS} testID="status" trigger={<Title label="Status" />} onAction={pick} />
            <Menu label="More" entries={MORE} testID="more" trigger={<Title label="More" />} onAction={pick} />
            <MenuBar menus={LONG} testID="long" title={menu => <Title label={String(menu.title)} />} onAction={pick} />
          </Bar>
        </ShellSurface>
      )}
      {isDockShown && (
        <ShellSurface name="menus-dock" level="aboveWindows" edge="bottom" align="center" thickness={28} keyboard="never">
          <Dock>
            <Menu label="Dock" entries={DOCK} testID="dock" trigger={<Title label="Dock" />} onAction={pick} />
          </Dock>
        </ShellSurface>
      )}
    </>
  );
};

render(<App />);

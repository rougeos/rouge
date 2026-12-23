// Menus out of a bar of the shell (test/shell_menus.py; T879): a top bar 28 points tall that never
// takes the keyboard, with a menu bar of two titles and a menu of its own. Each row picked is said
// on standard error ("shell-menus: picked=VALUE"), and the start once ("shell-menus: started"). The
// file SHELL_TEST_STATE, read again every 100 ms, takes the bar away (`{"isShown": false}`), with
// whatever menu is open in it, and brings it back.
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
const MENUS = [{ title: "File", entries: FILE }, { title: "Edit", entries: EDIT }];

//
// Props.
//

interface TitleProps {
  readonly label: string;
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

const TitleBox = tiwi.view`
  h-[28px]
  w-[80px]
  bg-[#c0c0c0]
`;

//
// Component.
//

const say = (what: string) => console.error(`shell-menus: ${what}`);

/** Whether the bar is shown, as the state file says. */
function useIsShown(): boolean {
  const [isShown, setIsShown] = useState(true);
  useEffect(() => {
    if (!STATE) return;
    const read = async () => {
      const { readFile } = await import("node:fs/promises");
      try {
        setIsShown(JSON.parse(await readFile(STATE, "utf8")).isShown !== false);
      } catch {
        // Not written yet.
      }
    };
    const timer = setInterval(read, 100);
    return () => clearInterval(timer);
  }, []);
  return isShown;
}

const Title: FC<TitleProps> = props => {
  const { label } = props;
  const host = usePressable({ label });

  return <TitleBox {...host} />;
};

const App: FC = () => {
  const isShown = useIsShown();
  const pick = (value: string) => say(`picked=${value}`);

  return isShown ? (
    <ShellSurface name="menus-bar" level="aboveWindows" edge="top" isSpaceReserved thickness={28} keyboard="never">
      <Bar>
        <MenuBar menus={MENUS} testID="bar" title={menu => <Title label={String(menu.title)} />} onAction={pick} />
        <Menu label="Status" entries={STATUS} testID="status" trigger={<Title label="Status" />} onAction={pick} />
      </Bar>
    </ShellSurface>
  ) : null;
};

say("started");
render(<App />);

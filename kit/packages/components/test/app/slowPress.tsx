// A menu and a button beside it, in an app that can be made slow (test/slow_press.py, T1553): when
// the file SLOW_PRESS_FILE appears, the app's thread says "slow-press: busy" and then answers
// nothing for BUSY_MS. Each press of the button is said on standard error. With SLOW_PRESS_SHELL
// set, the two are on a bar of the shell instead of in a window.
import { existsSync, unlinkSync } from "node:fs";
import { useEffect, type FC } from "react";
import { render, ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Menu, Row, usePressable, type MenuEntry } from "../../src/index.ts";

//
// Constants.
//

const FILE = process.env.SLOW_PRESS_FILE ?? "";
const IS_SHELL = !!process.env.SLOW_PRESS_SHELL;
const BUSY_MS = 400;
const ENTRIES: MenuEntry[] = [
  { value: "one", label: "One" },
  { value: "two", label: "Two" },
  { value: "three", label: "Three", submenu: [{ value: "deeper", label: "Deeper" }] },
];

//
// Props.
//

interface TitleProps {
  readonly label: string;
  readonly testID?: string;
  readonly onPress?: () => void;
}

//
// Style.
//

const Page = tiwi(Row)`
  w-full
  h-full
  items-start
  justify-between
  p-3
`;

const Bar = tiwi(Row)`
  w-full
  h-[28px]
  justify-between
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

const Title: FC<TitleProps> = props => {
  const { label, testID, onPress } = props;
  const host = usePressable({ label, onPress, testID });

  return <TitleBox {...host} />;
};

const App: FC = () => {
  useEffect(() => {
    const timer = setInterval(() => {
      if (!existsSync(FILE)) return;
      unlinkSync(FILE);
      console.error("slow-press: busy");
      const end = Date.now() + BUSY_MS;
      while (Date.now() < end);
    }, 20);
    return () => clearInterval(timer);
  }, []);
  const controls = (
    <>
      <Menu label="Menu" entries={ENTRIES} testID="edge" trigger={<Title label="Menu" />} onAction={() => {}} />
      <Title label="Behind" testID="behind" onPress={() => console.error("slow-press: pressed")} />
    </>
  );

  if (!IS_SHELL) return <Page>{controls}</Page>;

  return (
    <ShellSurface name="slow-press" level="aboveWindows" edge="top" isSpaceReserved thickness={28} keyboard="never">
      <Bar>{controls}</Bar>
    </ShellSurface>
  );
};

render(<App />);

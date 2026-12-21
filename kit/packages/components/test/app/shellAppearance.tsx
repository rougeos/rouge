// The system's appearance on a shell surface beside a window (test/shell_appearance.py, T330).
// One bundle, chosen by SHELL_TEST_MODE; both draw white in light and black in dark, from the
// system's appearance alone:
//   window  an ordinary window
//   bar     a top bar of 28 points that reserves its height
import type { FC } from "react";
import { render, ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const MODE = process.env.SHELL_TEST_MODE ?? "window";

//
// Style.
//

const Bar = tiwi.view`
  w-full
  h-[28px]
  bg-white
  dark:bg-black
`;

const Page = tiwi.view`
  w-full
  h-full
  bg-white
  dark:bg-black
`;

//
// Component.
//

const App: FC = () =>
  MODE === "bar" ? (
    <ShellSurface name="menu-bar" level="aboveWindows" edge="top" isSpaceReserved>
      <Bar />
    </ShellSurface>
  ) : (
    <Page />
  );

render(<App />);

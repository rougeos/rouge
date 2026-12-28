// The accent the person chose, in a window and on a shell surface (test/accent.py, T1530). One bundle,
// chosen by SHELL_TEST_MODE:
//   window  an ordinary window
//   bar     a top bar 28 points thick that reserves its height
// Each has two halves: the left in the class `bg-accent`, the right in the color that `useAccent` gives.
// `asked` says which colors a render was given, in order.
import type { FC } from "react";
import { render, ShellSurface, useAccent } from "@rouge-kit/react";
import { Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const MODE = process.env.SHELL_TEST_MODE ?? "window";
const asked: string[] = [];

//
// Style.
//

const Bar = tiwi(Row)`
  w-full
  h-[28px]
`;

const Page = tiwi(Row)`
  w-full
  h-full
`;

const Half = tiwi.view`
  w-1/2
  h-full
`;

const InClass = tiwi(Half)`
  bg-accent
`;

//
// Component.
//

const Halves: FC = () => {
  const accent = useAccent();
  if (asked.at(-1) !== accent) asked.push(accent);
  return (
    <>
      <InClass testID="class" />
      <Half testID="code" role="image" aria-label={asked.join(" ")} style={{ fill: accent }} />
    </>
  );
};

const App: FC = () =>
  MODE === "bar" ? (
    <ShellSurface name="menu-bar" level="aboveWindows" edge="top" isSpaceReserved thickness={28}>
      <Bar><Halves /></Bar>
    </ShellSurface>
  ) : (
    <Page><Halves /></Page>
  );

render(<App />);

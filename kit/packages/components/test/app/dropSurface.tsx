// A panel of the desktop that takes files dragged from an app's window, as a dock's Trash would
// (test/drag_out.py, test/drag_own.py; T2888, T2903): a surface at the bottom of the screen that takes the pointer by
// regions, with a tile that is such a region and one beside it that is not.
import { useState, type FC } from "react";
import { createConnection } from "node:net";
import { render, ShellSurface, type Dropped } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

const Bar = tiwi.view`
  flex
  flex-row
  items-end
  gap-8
  p-4
  w-full
  h-full
`;

const Tile = tiwi.view`
  w-24
  h-24
  rounded-lg
  bg-surface-1
`;

const Said = tiwi.text`
  text-primary
`;

//
// Component.
//

const App: FC = () => {
  const [got, setGot] = useState<readonly Dropped[]>([]);
  const [over, setOver] = useState<readonly string[]>([]);
  // What a dock does: hands the paths to the program it has them for, by a road of its own.
  const take = (dropped: Dropped) => {
    if (process.env.OWN_SOCK) createConnection(process.env.OWN_SOCK).end(JSON.stringify(dropped.files));
    setGot(was => [...was, dropped]);
  };
  const told = (tile: string) => (isOver: boolean) => setOver(was => [...was, `${tile} ${isOver}`]);
  return (
    <ShellSurface name="drop-bar" level="aboveWindows" edge="bottom" thickness={160} pointer="regions">
      <Bar>
        <Tile testID="bin" takesPointer takes={["files"]} onDrop={take} onDragOver={told("bin")} />
        <Tile testID="beside" takes={["files"]} onDrop={take} onDragOver={told("beside")} />
        <Said testID="got">{`got ${JSON.stringify(got)}`}</Said>
        <Said testID="over">{`over ${JSON.stringify(over)}`}</Said>
      </Bar>
    </ShellSurface>
  );
};

render(<App />);

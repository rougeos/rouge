// A window that takes files and text dragged from another app, and says what it got, and in `over`
// what it was told of drags coming and going (test/drag_out.py; T1627, T2888). Its upper part takes
// files and its lower part text; the window around them takes both.
import { useState, type FC } from "react";
import { render, type Dropped } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  p-2
  w-full
  h-full
  bg-surface-1
`;

const Zone = tiwi.view`
  h-48
  rounded-md
  bg-fill-1
`;

const Got = tiwi.text`
  text-primary
`;

//
// Component.
//

const App: FC = () => {
  const [got, setGot] = useState<readonly Dropped[]>([]);
  const [over, setOver] = useState<readonly string[]>([]);
  const take = (dropped: Dropped) => setGot(was => [...was, dropped]);
  const told = (zone: string) => (isOver: boolean) => setOver(was => [...was, `${zone} ${isOver}`]);
  return (
    <Page takes={["files", "text"]} onDrop={take} onDragOver={told("window")}>
      <Zone testID="files-zone" takes={["files"]} onDrop={take} onDragOver={told("files")} />
      <Zone testID="text-zone" takes={["text"]} onDrop={take} onDragOver={told("text")} />
      <Got testID="got">{`got ${JSON.stringify(got)}`}</Got>
      <Got testID="over">{`over ${JSON.stringify(over)}`}</Got>
    </Page>
  );
};

render(<App />);

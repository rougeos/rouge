// A window that takes files and text dragged from another app, and says what it got
// (test/drag_out.py; T1627).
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

const Got = tiwi.text`
  text-primary
`;

//
// Component.
//

const App: FC = () => {
  const [got, setGot] = useState<readonly Dropped[]>([]);
  return (
    <Page takes={["files", "text"]} onDrop={(dropped: Dropped) => setGot(was => [...was, dropped])}>
      <Got testID="got">{`got ${JSON.stringify(got)}`}</Got>
    </Page>
  );
};

render(<App />);

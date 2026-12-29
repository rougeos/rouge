// A row and a text that are dragged to another app's window (test/drag_out.py; T1627).
import { type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, List, type ListItem } from "../../src/index.ts";

//
// Constants.
//

const ITEMS: readonly ListItem[] = [
  { id: "file", title: "A file", offer: { files: [process.env.DRAG_FILE ?? "/nowhere"] } },
  { id: "text", title: "A text", offer: { text: "Dragged text" } },
];

//
// Style.
//

const Page = tiwi(Column)`
  p-2
  w-full
  h-full
  bg-surface-1
`;

//
// Component.
//

const App: FC = () => (
  <Page>
    <List label="Things" items={ITEMS} testID="things" />
  </Page>
);

render(<App />);

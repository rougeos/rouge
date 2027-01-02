// What a drag carries past the most a window reads (test/drag_out.py; T3172): a row of one file
// beside its path as text, one of 2,000 files beside theirs, whose addresses are over 1 MiB, and a
// text.
import { type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { dirname, join } from "node:path";
import { Column, List, type ListItem } from "../../src/index.ts";

//
// Constants.
//

const DRAGGED = process.env.DRAG_FILE ?? "/nowhere/dragged.txt";

// An accented letter is 2 bytes of a name and 6 of its address.
const MANY = Array.from({ length: 2000 }, (_, i) => join(dirname(DRAGGED), `${"é".repeat(100)}${i}`));

const ITEMS: readonly ListItem[] = [
  { id: "both", title: "A file", offer: { files: [DRAGGED], text: DRAGGED } },
  { id: "many", title: "2,000 files", offer: { files: MANY, text: MANY.join("\n") } },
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
    <List label="Things" items={ITEMS} testID="many" />
  </Page>
);

render(<App />);

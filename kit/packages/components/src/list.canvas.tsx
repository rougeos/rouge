// A list in a room that cuts its seventh row: press that row, or go to it with the arrow keys, and
// the whole row comes into view, with the list's own padding between it and the edge (T1953).
import { entry } from "@rouge-kit/canvas";
import { fileText } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { List, type ListItem } from "./list.tsx";
import { Preview } from "./preview.tsx";

//
// Constants.
//

const ITEMS: ListItem[] = Array.from({ length: 30 }, (_, i) => ({ id: `f${i + 1}`, title: `Invoice ${i + 1}`, icon: fileText }));

//
// Style.
//

// Six rows of 24 pt and half of the next under the padding above them.
const Frame = tiwi.view`
  flex
  flex-col
  w-[200px]
  h-[160px]
  border-hairline
  border-line-1
  bg-surface-1
  dark:bg-surface-2
`;

//
// Entries.
//

export const ListRowAtTheEdge = entry("List: a row at the edge", () => (
  <Preview>
    <Frame>
      <List label="Invoices" items={ITEMS} defaultSelected={["f3"]} testID="edge-list" />
    </Frame>
  </Preview>
), { group: "Components/List and Table", size: [280, 220] });

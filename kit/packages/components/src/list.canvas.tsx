// A list in a room that cuts its seventh row: press that row, or go to it with the arrow keys, and
// the whole row comes into view, with the list's own padding between it and the edge (T1953).
import { entry } from "@rouge-kit/canvas";
import { fileText, folderLock, folderOpen, searchX } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { List, type ListItem } from "./list.tsx";
import { Preview } from "./preview.tsx";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { EmptyState } from "./emptyState.tsx";
import { Row } from "./row.tsx";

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

const EmptyBox = tiwi(Column)`
  w-[344px]
  h-[260px]
  border-hairline
  border-line-1
  bg-surface-1
`;

const Empties = tiwi(Row)`
  gap-4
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

// The three cases of a folder (T2440): empty, a search with no matches, one that could not be read.
export const ListEmpty = entry("List: empty, no matches, failed", () => (
  <Empties>
    <EmptyBox>
      <List label="Receipts" items={[]} emptyContent={<EmptyState title="This Folder Is Empty" icon={folderOpen} />} />
    </EmptyBox>
    <EmptyBox>
      <List label="Results" items={[]} emptyContent={
        <EmptyState title="No Matching Items" icon={searchX}>
          <Button onPress={() => {}}>Clear Search</Button>
        </EmptyState>
      } />
    </EmptyBox>
    <EmptyBox>
      <List label="Documents" items={[]} emptyContent={
        <EmptyState title="Can’t Open This Folder" description="You don’t have permission to open this folder." icon={folderLock}>
          <Button variant="primary" onPress={() => {}}>Try Again</Button>
        </EmptyState>
      } />
    </EmptyBox>
  </Empties>
), { group: "Components/List and Table", size: [1112, 308], padding: 24 });

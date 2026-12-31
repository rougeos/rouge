// The file icons as Files shows them (T1128): its list with the focus and without it, a column of its
// columns, and its grid. All are the library's own controls. A press selects.
import { useState, type FC } from "react";
import { Column, drawnIcons, IconGrid, List, Row, RowDrawingSizeContext, SelectionLookContext, Table, Text, type TableColumn } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { FILE_ITEMS, type FileItem } from "./fileItems.ts";
import { todayIcons } from "./todayIcons.ts";

//
// Constants.
//

const FOCUSED = { focus: true };
const UNFOCUSED = {};
const SELECTED = ["documents", "pdf", "image"];

//
// Props.
//

interface FileListRoundProps {
  /** The side of a row's icon, in points. */
  readonly size: number;
  readonly isToday: boolean;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
  p-4
  bg-window-content
`;

const Views = tiwi(Row)`
  items-start
  gap-6
`;

const Pane = tiwi(Column)`
  gap-1
`;

const Body = tiwi(Column)`
  w-[270px]
  h-[378px]
`;

const Grid = tiwi(Column)`
  w-[1056px]
  h-[320px]
`;

//
// Component.
//

export const FileListRound: FC<FileListRoundProps> = props => {
  const { size, isToday } = props;
  const [inFocused, setInFocused] = useState<readonly string[]>(SELECTED);
  const [inBehind, setInBehind] = useState<readonly string[]>(SELECTED);
  const [inColumn, setInColumn] = useState<readonly string[]>(["downloads"]);
  const [inGrid, setInGrid] = useState<readonly string[]>(["documents", "pdf"]);
  const icons = isToday ? todayIcons : drawnIcons;
  const columns: readonly TableColumn<FileItem>[] = [{ id: "name", title: "Name", value: item => item.name, icon: item => icons[item.id] }];
  // A row's template is made once: another size or set is another list.
  const key = `${size}-${isToday}`;

  return (
    <Page>
      {/* Today's drawing at today's size is a row as it is today. */}
      <RowDrawingSizeContext.Provider value={isToday && size === 16 ? undefined : size}>
        <Views>
          <Pane>
            <Text $tone="secondary">List, in the front window</Text>
            <SelectionLookContext.Provider value={FOCUSED}>
              <Body><Table key={key} label="Files" rows={FILE_ITEMS} rowKey={item => item.id} columns={columns} selectionMode="multiple" selected={inFocused} onSelectionChange={setInFocused} className="grow" testID="focused" /></Body>
            </SelectionLookContext.Provider>
          </Pane>
          <Pane>
            <Text $tone="secondary">List, not focused</Text>
            <SelectionLookContext.Provider value={UNFOCUSED}>
              <Body><Table key={key} label="Files behind" rows={FILE_ITEMS} rowKey={item => item.id} columns={columns} selectionMode="multiple" selected={inBehind} onSelectionChange={setInBehind} className="grow" testID="behind" /></Body>
            </SelectionLookContext.Provider>
          </Pane>
          <Pane>
            <Text $tone="secondary">A column of Columns</Text>
            <SelectionLookContext.Provider value={FOCUSED}>
              <Body><List key={key} label="Files in a column" items={FILE_ITEMS.map(item => ({ id: item.id, title: item.name, icon: icons[item.id] }))} selectionMode="multiple" selected={inColumn} onSelectionChange={setInColumn} className="grow" testID="column" /></Body>
            </SelectionLookContext.Provider>
          </Pane>
        </Views>
      </RowDrawingSizeContext.Provider>
      <Text $tone="secondary">The grid</Text>
      <Grid>
        <IconGrid key={key} label="Files in a grid" items={FILE_ITEMS} itemKey={item => item.id} title={item => item.name} icon={item => icons[item.id]} iconSize={96} selectionMode="multiple" selected={inGrid} onSelectionChange={setInGrid} testID="grid" />
      </Grid>
    </Page>
  );
};

// One app's sidebar in the comparison of rows (T1593): the search field over its list, on the
// unified window's sidebar ground, as the apps lay theirs out.
import { useState, type FC } from "react";
import { List, SearchField, type ListItem } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface SidebarPaneProps {
  readonly name: string;
  readonly items: readonly ListItem[];
  readonly selected: string;
  readonly width: number;
  readonly isToday: boolean;
  readonly subtitleLines: 1 | 2;
  /** What the app passes of its own today: Notes' row height and its wrapper's inset. */
  readonly todayRowHeight?: number;
  readonly isTodayInset?: boolean;
  /** Messages passes where the time goes today. */
  readonly isTodayOnTitle?: boolean;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi.view`
  flex
  flex-col
  gap-1.5
`;

const Name = tiwi.text`
  text-xs
  text-secondary
  font-semibold
  px-4
`;

const Pane = tiwi.view`
  flex
  flex-col
  h-[520px]
  pt-2.5
  rounded-xl
  corner-continuous
  bg-chrome

  ${{
    inset: "px-2",
  }}
`;

const Search = tiwi.view`
  shrink-0
  px-2.5
  pb-2
`;

//
// Component.
//

export const SidebarPane: FC<SidebarPaneProps> = props => {
  const { name, items, selected, width, isToday, subtitleLines, todayRowHeight, isTodayInset, isTodayOnTitle, testID } = props;
  const [search, setSearch] = useState("");
  const [picked, setPicked] = useState(selected);

  return (
    <Layout role="none">
      <Name>{name}</Name>
      <Pane role="none" $inset={isToday && isTodayInset} style={{ w: width }}>
        <Search role="none"><SearchField value={search} onChange={setSearch} size="large" testID={`${testID}-search`} /></Search>
        {/* A list makes its row once: made again when the form of the row changes. */}
        <List
          key={`${isToday}-${subtitleLines}`}
          label={name}
          items={items}
          selected={[picked]}
          rowHeight={isToday ? todayRowHeight : undefined}
          accessoryPlacement={isToday && isTodayOnTitle ? "title" : "center"}
          subtitleLines={subtitleLines}
          isTodayRow={isToday}
          look="accent"
          isInSidebar
          className="grow min-h-0"
          testID={testID}
          onSelectionChange={ids => setPicked(ids[0] ?? picked)}
        />
      </Pane>
    </Layout>
  );
};

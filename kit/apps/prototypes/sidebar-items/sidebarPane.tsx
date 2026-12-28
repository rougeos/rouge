// One app's sidebar: the search field over its list, on the unified window's sidebar ground, as
// the apps lay theirs out (T1593).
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
`;

const Items = tiwi(List)`
  grow
  min-h-0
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
  const { name, items, selected, width, testID } = props;
  const [search, setSearch] = useState("");
  const [picked, setPicked] = useState(selected);

  // Each sidebar is a group of its own: without one, the names and search fields of the three
  // would be read as one row.
  return (
    <Layout role="group" aria-label={name}>
      <Name>{name}</Name>
      <Pane role="none" style={{ w: width }}>
        <Search role="none"><SearchField value={search} onChange={setSearch} size="large" testID={`${testID}-search`} /></Search>
        <Items
          label={name}
          items={items}
          selected={[picked]}
          isInSidebar
          testID={testID}
          onSelectionChange={ids => setPicked(ids[0] ?? picked)}
        />
      </Pane>
    </Layout>
  );
};

// Lists in a sidebar whose items have a line under their title, for the check of the one row they
// have (test/sidebar_rows.py, T1593): with no picture, with discs, with icons, with a second line,
// one outside a sidebar, and one whose items change under it.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { folder } from "@rouge-kit/icons";
import { Button, Column, List, Row, SelectionLookContext, type ListItem } from "../../src/index.ts";

//
// Constants.
//

const PLAIN: readonly ListItem[] = [
  { id: "a", title: "Alpha", subtitle: "Under alpha", accessory: "4:12 PM" },
  { id: "b", title: "Bravo", accessory: "Monday" },
  { id: "c", title: "Charlie", subtitle: "Under charlie", badge: 3 },
];
const PICTURED: readonly ListItem[] = PLAIN.map(item => ({ ...item, avatar: "AB" }));
const ICONS: readonly ListItem[] = PLAIN.map(item => ({ ...item, icon: folder }));
const DETAILS: readonly ListItem[] = [
  { id: "a", title: "Alpha", subtitle: "A subject", detail: "Its first words", accessory: "4:12 PM" },
  { id: "b", title: "Bravo", subtitle: "Another subject", accessory: "Monday" },
];

//
// Style.
//

const Layout = tiwi(Row)`
  gap-3
  p-3
`;

const Stack = tiwi(Column)`
  gap-3
`;

const Box = tiwi.view`
  flex
  flex-col
  w-[260px]
  h-[240px]
`;

//
// Component.
//

export const SidebarRows: FC = () => {
  const [hasDetail, setHasDetail] = useState(false);

  return (
    <Layout>
      <Stack>
        <Box><List testID="plain" label="Plain" items={PLAIN} isInSidebar size="small" rowHeight={30} accessoryPlacement="center" className="grow" /></Box>
        <Box><List testID="content" label="Content" items={PLAIN} className="grow" /></Box>
      </Stack>
      <Stack>
        <Box><List testID="pictured" label="Pictured" items={PICTURED} isInSidebar className="grow" /></Box>
        <Box><List testID="icons" label="Icons" items={ICONS} isInSidebar className="grow" /></Box>
      </Stack>
      <Stack>
        {/* Drawn as focused: the selected row is on the accent. */}
        <SelectionLookContext.Provider value={{ focus: true }}>
          <Box><List testID="details" label="Details" items={DETAILS} isInSidebar defaultSelected={["a"]} className="grow" /></Box>
        </SelectionLookContext.Provider>
        <Box><List testID="grows" label="Grows" items={hasDetail ? DETAILS : PLAIN} isInSidebar className="grow" /></Box>
        <Button testID="grow" onPress={() => setHasDetail(true)}>Add a second line</Button>
      </Stack>
    </Layout>
  );
};

render(<SidebarRows />);

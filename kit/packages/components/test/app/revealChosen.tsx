// A sidebar and a sidebar's List with more rows than fit, whose rows fade toward both ends, for the
// check that a row chosen with the pointer comes wholly clear of the fade (test/reveal_chosen.py,
// T372).
import { type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { fileText } from "@rouge-kit/icons";
import { List, Row, Sidebar, type ListItem, type SidebarSection } from "../../src/index.ts";

//
// Constants.
//

const NUMBERS = Array.from({ length: 24 }, (_, i) => i);
const SECTIONS: SidebarSection[] = [{ id: "all", title: "Folders", items: NUMBERS.map((i) => ({ id: `f${i}`, label: `Folder ${i}`, icon: fileText })) }];
const ITEMS: ListItem[] = NUMBERS.map((i) => ({ id: `f${i}`, title: `Invoice ${i}`, icon: fileText }));

//
// Style.
//

const Page = tiwi(Row)`
  items-start
  gap-4
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Pane = tiwi.view`
  flex
  flex-col
  w-[220px]
  h-[250px]
  shrink-0
`;

//
// Component.
//

const RevealChosen: FC = () => (
  <Page role="none">
    <Pane role="none">
      <Sidebar sections={SECTIONS} label="Folders" testID="bar" />
    </Pane>
    <Pane role="none">
      <List items={ITEMS} label="Invoices" isInSidebar testID="lst" />
    </Pane>
  </Page>
);

render(<RevealChosen />);

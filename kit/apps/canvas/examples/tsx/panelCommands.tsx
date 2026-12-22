// example:start
import { useState, type FC } from "react";
import {
  command, CommandScope, CommandWindow, defineShortcuts, item, role, SelectAll, useCommandHandler, useCommandRegistry,
  type MenuBarMenu,
} from "@rouge-kit/commands";
import { Button, Column, CommandMenuBar, List, Row, type ListItem } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

// One command of the app's own; Select All is a standard one.
const Delete = command("edit.delete", { title: "Delete" });

const KEYMAP = defineShortcuts([Delete, SelectAll], {
  "edit.delete": { default: "Delete", mac: "Mod+Backspace" },
  "edit.selectAll": "Mod+A",
});

// The menu bar runs a command in the panel that has the focus, or had it last.
const MENUS: MenuBarMenu[] = [
  { title: "Edit", items: [item(Delete), role("selectAll")] },
];

//
// Props.
//

interface PanelProps {
  readonly name: string;
  readonly label: string;
  readonly defaultItems: readonly ListItem[];
  readonly defaultSelected: readonly string[];
  /** The panel the window starts in: its list takes the focus as the window opens. */
  readonly shouldAutoFocus?: boolean;
  readonly testID: string;
}

interface PanelHandlersProps {
  readonly hasItems: boolean;
  readonly hasSelection: boolean;
  readonly onDelete: () => void;
  readonly onSelectAll: () => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-2
  w-[480px]
`;

const Panels = tiwi(Row)`
  gap-3
  h-48
`;

//
// Component.
//

// The panel's handlers, inside its scope: each panel handles Delete and Select All its own way.
const PanelHandlers: FC<PanelHandlersProps> = props => {
  const { hasItems, hasSelection, onDelete, onSelectAll } = props;
  useCommandHandler(Delete, onDelete, { isEnabled: hasSelection });
  useCommandHandler(SelectAll, onSelectAll, { isEnabled: hasItems });
  return null;
};

// A panel is a focus scope: its handlers count for keys and the menu bar while the focus is in
// it, or was in it last. Two panels each handling Delete are not a conflict.
const Panel: FC<PanelProps> = props => {
  const { name, label, defaultItems, defaultSelected, shouldAutoFocus, testID } = props;
  const [items, setItems] = useState(defaultItems);
  const [selected, setSelected] = useState<readonly string[]>(defaultSelected);

  return (
    <CommandScope name={name} isFocusScope className="grow">
      <PanelHandlers
        hasItems={items.length > 0}
        hasSelection={selected.length > 0}
        onDelete={() => { setItems(items.filter((it) => !selected.includes(it.id))); setSelected([]); }}
        onSelectAll={() => setSelected(items.map((it) => it.id))}
      />
      <List
        label={label}
        items={items}
        selectionMode="multiple"
        selected={selected}
        shouldAutoFocus={shouldAutoFocus}
        testID={testID}
        onSelectionChange={setSelected}
      />
    </CommandScope>
  );
};

// One registry for the window; the menu bar above the two panels is drawn from it.
export const PanelCommands: FC = () => {
  const registry = useCommandRegistry(KEYMAP, MENUS);

  return (
    <CommandWindow registry={registry}>
      <Layout>
        <CommandMenuBar registry={registry} testID="panels-bar" title={(m) => <Button>{m.title}</Button>} />
        <Panels>
          <Panel name="drafts" label="Drafts" defaultItems={DRAFTS} defaultSelected={["d2"]} shouldAutoFocus testID="panels-drafts" />
          <Panel name="archive" label="Archive" defaultItems={ARCHIVE} defaultSelected={["a2"]} testID="panels-archive" />
        </Panels>
      </Layout>
    </CommandWindow>
  );
};
// example:end

// The two lists' items (not shown on the page).
const DRAFTS: ListItem[] = [
  { id: "d1", title: "Quarterly report" },
  { id: "d2", title: "Meeting notes" },
  { id: "d3", title: "Budget" },
  { id: "d4", title: "Travel plan" },
];

const ARCHIVE: ListItem[] = [
  { id: "a1", title: "Old invoice" },
  { id: "a2", title: "Last year's report" },
  { id: "a3", title: "Draft contract" },
  { id: "a4", title: "Receipts" },
];

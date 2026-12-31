// What a screen reader is told of a choice, for `assistive.choice` in test/assistive.py (T2623): one of a
// table, a list and the icon grid (`KIT_CHOICE`) over made-up folders, as a file browser shows them. Mod+O opens
// the chosen folder, with nothing chosen in it; Mod+[ goes back, with the folder left chosen.
import { useState, type FC } from "react";
import { CommandWindow, command, defineShortcuts, useCommandHandler, useCommandRegistry, STANDARD_SHORTCUTS, Back } from "@rouge-kit/commands";
import { fileText, folder } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, IconGrid, List, Table, type TableColumn } from "../../src/index.ts";

//
// Types.
//

interface Entry {
  readonly id: string;
  readonly name: string;
  readonly isFolder?: boolean;
}

interface Place {
  readonly name: string;
  readonly selected: readonly string[];
}

//
// Constants.
//

const files = (...names: readonly string[]): readonly Entry[] => names.map((name) => ({ id: name.toLowerCase(), name }));
const FOLDERS: Record<string, readonly Entry[]> = {
  Home: [{ id: "change", name: "Change", isFolder: true }, { id: "study", name: "Study", isFolder: true }, ...files("Readme")],
  Study: files("Marker"),
  Change: files("Alpha", "Bravo", "Cedar", "Delta", "Echo"),
};
const Open = command("file.open", { title: t`Open` });
const KEYMAP = defineShortcuts([Open, Back], { "file.open": "Mod+O", "go.back": STANDARD_SHORTCUTS["go.back"] });
const COLUMNS: TableColumn<Entry>[] = [{ id: "name", title: "Name", value: (e) => e.name }];

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  h-full
  bg-surface-1
`;

//
// Component.
//

const Browser: FC = () => {
  const [place, setPlace] = useState<Place>({ name: "Home", selected: [] });
  const entries = FOLDERS[place.name]!;
  const select = (selected: readonly string[]) => setPlace((p) => ({ ...p, selected }));
  const opened = entries.find((e) => e.isFolder && place.selected.length === 1 && place.selected[0] === e.id);
  useCommandHandler(Open, () => setPlace({ name: opened!.name, selected: [] }), { isEnabled: !!opened });
  useCommandHandler(Back, () => setPlace({ name: "Home", selected: [place.name.toLowerCase()] }), { isEnabled: place.name !== "Home" });
  return (
    <Layout>
      <Button>Before</Button>
      {process.env.KIT_CHOICE === "list" ? (
        <List label={place.name} contentKey={place.name} selected={place.selected} onSelectionChange={select} shouldAutoFocus testID="choice" className="grow" items={entries.map((e) => ({ id: e.id, title: e.name, icon: e.isFolder ? folder : fileText }))} selectionMode="multiple" />
      ) : process.env.KIT_CHOICE === "grid" ? (
        <IconGrid label={place.name} contentKey={place.name} selected={place.selected} onSelectionChange={select} shouldAutoFocus testID="choice" className="grow" items={entries} itemKey={(e) => e.id} title={(e) => e.name} icon={(e) => (e.isFolder ? folder : fileText)} />
      ) : (
        <Table label={place.name} contentKey={place.name} selected={place.selected} onSelectionChange={select} shouldAutoFocus testID="choice" className="grow" rows={entries} rowKey={(e) => e.id} columns={COLUMNS} />
      )}
    </Layout>
  );
};

const App: FC = () => {
  const registry = useCommandRegistry(KEYMAP);

  return (
    <CommandWindow registry={registry}>
      <Browser />
    </CommandWindow>
  );
};

render(<App />);

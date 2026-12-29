// The menu of a sidebar's rows (test/row_menu_sidebar.py; T2060): a sidebar with a nested row, a row
// that opens nothing ("Vault"), a disabled one and enough more to scroll, inside a ContextMenu whose
// entries are made for the rows; a table with a cell to edit; and a sidebar inside a ContextMenu with a
// plain list. The readouts tell the selection, every row the app was told of, what was chosen for which
// rows, and every answer the entries were asked for since the last time.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { eject, folder } from "@rouge-kit/icons";
import {
  Button, Column, ContextMenu, Row as Line, Sidebar, Table, type MenuEntry, type SidebarItem, type SidebarSection, type TableColumn,
} from "../../src/index.ts";

//
// Types.
//

interface File {
  readonly id: string;
  readonly name: string;
}

//
// Constants.
//

const FILES: readonly File[] = [{ id: "f0", name: "Notes" }, { id: "f1", name: "Plans" }];
const COLUMNS: readonly TableColumn<File>[] = [{ id: "name", title: "Name", value: file => file.name }];
const PLAIN: MenuEntry[] = [{ value: "cut", label: "Cut" }, { value: "copy", label: "Copy" }];
const MORE: readonly SidebarItem[] = Array.from({ length: 30 }, (_, i) => ({ id: `m${i}`, label: `More ${i}`, icon: folder }));
const ACTIONS = [{ id: "eject", label: "Eject", icon: eject }];
// Long enough for a key or two, on a slow runner.
const SOON_MS = 1500;

const keyOf = (file: File) => file.id;

/** Every list of rows the entries were asked for. */
const asked = new Set<string>();

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly value: string;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-2
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Pane = tiwi(Column)`
  w-[260px]
  h-[330px]
`;

const TablePane = tiwi(Column)`
  w-[420px]
  h-[90px]
`;

const PlainPane = tiwi(Column)`
  w-[260px]
  h-[50px]
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${value}`}>{id}</Readout>;
};

const App: FC = () => {
  const [selected, setSelected] = useState<string | null>("home");
  const [told, setTold] = useState("");
  const [done, setDone] = useState("");
  const [plain, setPlain] = useState("");
  const [answers, setAnswers] = useState("");
  const [vault, setVault] = useState<"away" | "here" | "gone">("away");
  const [draft, setDraft] = useState<string>();
  const [commits, setCommits] = useState(0);
  const [isVariant, setVariant] = useState(false);
  const [isFew, setFew] = useState(false);
  const [isEmpty, setEmpty] = useState(false);

  const sections: SidebarSection[] = [{
    id: "favorites",
    title: "Favorites",
    items: [
      { id: "home", label: "Home", icon: folder },
      { id: "docs", label: "Documents", icon: folder, children: [{ id: "a", label: "Maps", icon: folder }, { id: "b", label: "Maps", icon: folder }] },
      { id: "projects", label: "Projects", icon: folder },
      ...(vault === "gone" ? [] : [{
        id: "vault", label: "Vault", icon: folder, isOpenable: vault === "here", badge: "Away", badgeLabel: "Not connected", actions: ["eject"],
      }]),
      { id: "off", label: "Off", icon: folder, isDisabled: true },
      { id: "downloads", label: "Downloads", icon: folder, actions: [] },
      ...(isFew ? [] : MORE),
    ],
  }];
  const entriesFor = (keys: readonly string[]): MenuEntry[] => {
    asked.add(keys.join("+") || "none");
    if (keys.length === 0) {
      return [{ value: "new", label: "New Folder" }];
    }
    return [{ value: "act", label: `Act on ${keys.join("+")}` }, { value: "remove", label: "Remove" }];
  };
  const soon = (act: () => void) => () => {
    setTimeout(act, SOON_MS);
  };
  const tell = () => {
    setAnswers([...asked].join(","));
    asked.clear();
  };

  return (
    <Page>
      <Pane>
        <ContextMenu label="Favorite" entries={entriesFor} shouldFill testID="area" onAction={(value, keys) => setDone(`${value}:${keys.join("+")}`)}>
          <Sidebar key={isVariant ? "variant" : "plain"} testID="sb" label="Places" sections={isEmpty ? [] : sections} defaultExpanded={["docs"]}
            chevron={isVariant ? "icon" : "end"} look={isVariant ? "accent" : "fill"} topInset={isVariant ? 24 : 0} actions={ACTIONS} actionsShown="always"
            selected={selected} onSelect={id => { setSelected(id); setTold(was => `${was}${id},`); }}
            onAction={(row, action) => setDone(`${action}:${row}`)} />
        </ContextMenu>
      </Pane>
      <TablePane>
        <Table testID="t" label="Files" rows={FILES} rowKey={keyOf} columns={COLUMNS} className="grow"
          edit={draft === undefined ? undefined : {
            row: "f1", column: "name", label: "Name", text: draft,
            onCommit: () => { setDraft(undefined); setCommits(n => n + 1); }, onCancel: () => setDraft(undefined),
          }} />
      </TablePane>
      <PlainPane>
        <ContextMenu label="Edit" entries={PLAIN} shouldFill testID="plain" onAction={setPlain}>
          <Sidebar testID="p" label="Others" sections={[{ id: "others", items: [{ id: "one", label: "One" }] }]} />
        </ContextMenu>
      </PlainPane>
      <Line>
        <Button testID="do-tell" onPress={tell}>Tell</Button>
        <Button testID="do-forget" onPress={() => { setTold(""); setDone(""); }}>Forget</Button>
        <Button testID="do-home" onPress={() => setSelected("home")}>Home</Button>
        <Button testID="do-projects" onPress={() => setSelected("projects")}>Projects</Button>
        <Button testID="do-none" onPress={() => setSelected(null)}>None</Button>
      </Line>
      <Line>
        <Button testID="do-away" onPress={() => setVault("away")}>Away</Button>
        <Button testID="do-empty" onPress={() => setEmpty(true)}>Empty</Button>
        <Button testID="soon-here" onPress={soon(() => setVault("here"))}>Here</Button>
        <Button testID="soon-gone" onPress={soon(() => setVault("gone"))}>Gone</Button>
      </Line>
      <Line>
        <Button testID="soon-home" onPress={soon(() => setSelected("home"))}>Home soon</Button>
        <Button testID="do-edit" onPress={() => setDraft("Plans")}>Edit</Button>
        <Button testID="do-variant" onPress={() => setVariant(true)}>Variant</Button>
        <Button testID="do-few" onPress={() => setFew(true)}>Few</Button>
        <Button testID="do-all" onPress={() => setFew(false)}>All</Button>
      </Line>
      <Out id="out-selected" value={selected ?? ""} />
      <Out id="out-told" value={told} />
      <Out id="out-done" value={done} />
      <Out id="out-plain" value={plain} />
      <Out id="out-asked" value={answers} />
      <Out id="out-commits" value={String(commits)} />
    </Page>
  );
};

render(<App />);

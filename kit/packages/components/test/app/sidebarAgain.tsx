// Two sidebars for the press on a row that is selected already (test/sidebar_again.py; T2926): `sb`
// has `onPressSelected`, `plain` has none. The readouts tell every call, in order.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { download, folder, house, x } from "@rouge-kit/icons";
import { Button, Column, ContextMenu, Row, Sidebar, type MenuEntry, type SidebarSection } from "../../src/index.ts";

//
// Constants.
//

const SECTIONS: SidebarSection[] = [
  {
    id: "places",
    title: "Places",
    items: [
      { id: "home", label: "Home", icon: house },
      { id: "documents", label: "Documents", icon: folder, isMovable: true, children: [{ id: "invoices", label: "Invoices", icon: folder }] },
      { id: "projects", label: "Projects", icon: folder, isMovable: true },
      { id: "downloads", label: "Downloads", icon: download, isMovable: true, busyAction: "sync" },
      { id: "more", label: "More 3", icon: folder, isMovable: true },
    ],
  },
];
const ACTIONS = [{ id: "drop", icon: x, label: "Remove" }, { id: "sync", icon: download, label: "Sync" }];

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

const Panes = tiwi(Row)`
  gap-4
  h-[260px]
`;

const Pane = tiwi(Column)`
  w-[240px]
  h-full
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;

  return <Readout testID={`out-${id}`} role="status" aria-label={`out-${id}=${value}`}>{value}</Readout>;
};

const Example: FC = () => {
  const [selected, setSelected] = useState<string | null>("projects");
  const [plain, setPlain] = useState<string | null>("projects");
  const [log, setLog] = useState<readonly string[]>([]);
  const add = (entry: string) => setLog(all => [...all, entry]);
  const reset = () => {
    setSelected("projects");
    setPlain("projects");
    setLog([]);
  };
  const entries = (): MenuEntry[] => [{ value: "open", label: "Open" }];

  return (
    <Page>
      <Panes>
        <Pane>
          <ContextMenu label="Place" entries={entries} onAction={() => add("menu")} shouldFill testID="places">
            <Sidebar testID="sb" label="Places" sections={SECTIONS} selected={selected} defaultExpanded={["documents"]} actions={ACTIONS}
              onSelect={id => { setSelected(id); add(`select:${id}`); }} onPressSelected={id => add(`again:${id}`)}
              onExpandedChange={() => add("expanded")} onAction={(row, action) => add(`action:${row}:${action}`)}
              onReorder={(id, before) => add(`move:${id}>${before ?? "end"}`)} />
          </ContextMenu>
        </Pane>
        <Pane>
          <Sidebar testID="plain" label="Plain" sections={SECTIONS} selected={plain} onSelect={id => { setPlain(id); add(`plain:${id}`); }} />
        </Pane>
      </Panes>
      <Out id="log" value={log.join(" ")} />
      <Row>
        <Button testID="do-reset" onPress={reset}>Reset</Button>
        <Button testID="do-home" onPress={() => setSelected("home")}>Select Home</Button>
        <Button testID="do-default" isDefault onPress={() => add("default")}>Default</Button>
      </Row>
    </Page>
  );
};

render(<Example />);

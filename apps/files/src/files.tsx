import { useMemo, useState, type FC } from "react";
import { CommandScope, CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { Column, Row, Sidebar, WindowContent, WindowFrame, type SidebarSection, type TableSort } from "@rouge-kit/components";
import { download, fileText, house, image, monitor, music } from "@rouge-kit/icons";
import { plural, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { FILES_KEYMAP } from "./commands.ts";
import { FilesTable } from "./filesTable.tsx";
import { FilesToolbar } from "./filesToolbar.tsx";
import { useFolder } from "./useFolder.ts";

//
// Types.
//

interface Visit {
  readonly path: string;
  readonly selected: readonly string[];
  readonly search: string;
}

//
// Constants.
//

const ORDER = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });
const FAVORITES = new Map([
  ["Desktop", monitor],
  ["Documents", fileText],
  ["Downloads", download],
  ["Pictures", image],
  ["Music", music],
]);

//
// Props.
//

export interface FilesProps {
  readonly isAppWindow?: boolean;
  readonly testID: string;
}

//
// Style.
//

const Body = tiwi(Row)`
  w-full
  h-full
  min-h-0
`;

const SidePane = tiwi(Column)`
  w-[200px]
  shrink-0
  h-full
  pt-1
`;

//
// Component.
//

export const Files: FC<FilesProps> = props => {
  const { isAppWindow, testID } = props;
  const registry = useCommandRegistry(FILES_KEYMAP);
  const [visits, setVisits] = useState<Visit[]>([{ path: "", selected: [], search: "" }]);
  const [at, setAt] = useState(0);
  const [sort, setSort] = useState<TableSort>({ column: "name", direction: "ascending" });
  const { path, selected, search } = visits[at];
  const { snapshot: home } = useFolder("");
  const { snapshot, preload } = useFolder(path);
  const name = path.split("/").at(-1) ?? "";
  const title = name || t`Home`;

  const sections = useMemo<SidebarSection[]>(() => {
    const folders = new Set(home?.entries.filter(entry => entry.kind === "directory").map(entry => entry.name));
    return [{
      id: "favorites", title: t`Favorites`, items: [
        { id: "/", label: t`Home`, icon: house },
        ...Array.from(FAVORITES).filter(([key]) => folders.has(key)).map(([key, icon]) => ({ id: key, label: key, icon })),
      ],
    }];
  }, [home]);

  const rows = useMemo(() => {
    const needle = search.toLocaleLowerCase();
    const visible = snapshot?.entries.filter(entry => !needle || entry.name.toLocaleLowerCase().includes(needle)) ?? [];
    const direction = sort.direction === "ascending" ? 1 : -1;
    return visible.sort((a, b) => direction * ORDER.compare(a.name, b.name));
  }, [snapshot, search, sort]);
  const byName = useMemo(() => new Map(rows.map(row => [row.name, row])), [rows]);
  const shown = selected.filter(key => byName.has(key));

  const go = (target: string, selection: string[] = []) => {
    if (target === path) {
      return;
    }
    setVisits([...visits.slice(0, at + 1), { path: target, selected: selection, search: "" }]);
    setAt(at + 1);
  };
  const child = (key: string) => path ? `${path}/${key}` : key;
  const update = (change: Partial<Pick<Visit, "search" | "selected">>) => {
    setVisits(current => current.map((visit, index) => index === at ? { ...visit, ...change } : visit));
  };
  const selectedCount = shown.length;
  const count = rows.length;
  const subtitle = snapshot === undefined ? t`Opening…`
    : snapshot.error ? t`Unavailable`
    : selectedCount ? t`${plural(selectedCount, { one: "# item selected", other: "# items selected" })}`
    : t`${plural(count, { one: "# item", other: "# items" })}`;

  return (
    <CommandWindow registry={registry}>
      <WindowFrame
        title={title}
        isAppWindow={isAppWindow}
        width={980}
        height={600}
        toolbar={
          <FilesToolbar
            title={title}
            subtitle={subtitle}
            search={search}
            canGoBack={at > 0}
            canGoForward={at + 1 < visits.length}
            hasParent={path !== ""}
            testID={`${testID}-toolbar`}
            onStep={by => setAt(at + by)}
            onParent={() => go(path.split("/").slice(0, -1).join("/"), [name])}
            onSearch={value => update({ search: value, selected: [] })}
          />
        }
        layout="unified"
        testID={testID}
      >
        <Body role="none">
          <SidePane role="none">
            <CommandScope name="sidebar" isFocusScope className="grow">
              <Sidebar
                label={t`Places`}
                sections={sections}
                selected={path || "/"}
                testID={`${testID}-sidebar`}
                onSelect={id => go(id === "/" ? "" : id)}
              />
            </CommandScope>
          </SidePane>
          <WindowContent testID={`${testID}-content`}>
            <CommandScope name="table" isFocusScope className="grow">
              <FilesTable
                path={path}
                title={title}
                rows={rows}
                selected={shown}
                sort={sort}
                emptyText={snapshot === undefined ? t`Opening folder…` : snapshot.error ? t`Can’t open this folder`
                  : search ? t`No matches` : t`This folder is empty`}
                testID={`${testID}-table`}
                onSelect={keys => {
                  update({ selected: keys });
                  if (keys.length === 1 && byName.get(keys[0])?.kind === "directory") {
                    preload(child(keys[0]));
                  }
                }}
                onSort={setSort}
                onOpen={key => go(child(key))}
              />
            </CommandScope>
          </WindowContent>
        </Body>
      </WindowFrame>
    </CommandWindow>
  );
};

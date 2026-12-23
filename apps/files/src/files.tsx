import { useMemo, type FC } from "react";
import { CommandScope, CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { Column, Row, Sidebar, WindowContent, WindowFrame, type SidebarSection, type TableSort } from "@rouge-kit/components";
import { download, fileText, house, monitor } from "@rouge-kit/icons";
import { plural, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { FILES_KEYMAP } from "./commands.ts";
import { FilesTable } from "./filesTable.tsx";
import { FilesToolbar } from "./filesToolbar.tsx";
import { useFolder } from "./useFolder.ts";
import { useNavigation } from "./useNavigation.ts";
import { useWindowState } from "./useWindowState.ts";
import { visibleSelection } from "./windowState.ts";

//
// Constants.
//

const ORDER = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });
const FAVORITES = new Map([
  ["Desktop", monitor],
  ["Documents", fileText],
  ["Downloads", download],
]);
const FAVORITE_NAMES = Array.from(FAVORITES.keys());

//
// Props.
//

export interface FilesProps {
  readonly isAppWindow?: boolean;
  readonly testID: string;
  readonly onVisit?: (go: (path: string) => void) => void;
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
`;

//
// Component.
//

export const Files: FC<FilesProps> = props => {
  const { isAppWindow, testID, onVisit } = props;
  const registry = useCommandRegistry(FILES_KEYMAP);
  const view = useWindowState();
  const { state, update } = view;
  const { path, direction } = state;
  const { search, canGoBack, canGoForward, hasParent, go, step, parent, setSearch } = useNavigation(view, onVisit);
  const sort = useMemo<TableSort>(() => ({ column: "name", direction }), [direction]);
  const { snapshot: home } = useFolder("", FAVORITE_NAMES);
  const { snapshot, preload, byteTitle } = useFolder(path);
  const name = path.split("/").at(-1) ?? "";
  const title = byteTitle || name || t`Home`;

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
    const visible = snapshot?.entries.filter(entry => !needle || (entry.label ?? entry.name).toLocaleLowerCase().includes(needle)) ?? [];
    const direction = sort.direction === "ascending" ? 1 : -1;
    return visible.sort((a, b) => {
      const isFolderA = a.kind === "directory";
      const isFolderB = b.kind === "directory";
      if (isFolderA !== isFolderB) {
        return isFolderA ? -1 : 1;
      }
      return direction * ORDER.compare(a.label ?? a.name, b.label ?? b.name);
    });
  }, [snapshot, search, sort]);
  const byName = useMemo(() => new Map(rows.map(row => [row.name, row])), [rows]);
  const shown = visibleSelection(state, byName);

  const child = (key: string) => path ? `${path}/${key}` : key;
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
            canGoBack={canGoBack}
            canGoForward={canGoForward}
            hasParent={hasParent}
            testID={`${testID}-toolbar`}
            onStep={step}
            onParent={parent}
            onSearch={setSearch}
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
                onSort={next => update({ direction: next.direction })}
                onOpen={key => go(child(key))}
              />
            </CommandScope>
          </WindowContent>
        </Body>
      </WindowFrame>
    </CommandWindow>
  );
};

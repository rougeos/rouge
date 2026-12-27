import { useMemo, type FC } from "react";
import { CommandScope, CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { Column, Row, Sidebar, WindowContent, WindowFrame, type SidebarSection, type TableSort } from "@rouge-kit/components";
import { download, fileText, house, monitor } from "@rouge-kit/icons";
import { plural, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { FILES_KEYMAP, FILES_MENUS } from "./commands.ts";
import { FilesTable } from "./filesTable.tsx";
import { FilesToolbar } from "./filesToolbar.tsx";
import { folderRows } from "./folderRows.ts";
import { useFolder } from "./useFolder.ts";
import { useNavigation, type VisitHandler } from "./useNavigation.ts";
import { useWindowState } from "./useWindowState.ts";
import { visibleSelection } from "./windowState.ts";

//
// Constants.
//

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
  readonly onVisit?: VisitHandler;
  readonly onSearch?: () => void;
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
  const { isAppWindow, testID, onVisit, onSearch } = props;
  const registry = useCommandRegistry(FILES_KEYMAP, isAppWindow ? FILES_MENUS : undefined);
  const view = useWindowState();
  const { state, update } = view;
  const { path, direction } = state;
  const { contentKey, search, canGoBack, canGoForward, hasParent, go, select, openFolder, step, parent, setSearch } =
    useNavigation(view, onVisit, onSearch);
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

  const { rows, byName } = useMemo(() => folderRows(snapshot, direction, search), [snapshot, direction, search]);
  const shown = visibleSelection(state, byName);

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
                contentKey={contentKey}
                title={title}
                snapshot={snapshot}
                rows={rows}
                byName={byName}
                selected={shown}
                sort={sort}
                emptyText={snapshot === undefined ? t`Opening folder…` : snapshot.error ? t`Can’t open this folder`
                  : search ? t`No matches` : t`This folder is empty`}
                testID={`${testID}-table`}
                onSelect={keys => {
                  select(keys);
                  if (keys.length === 1 && byName.get(keys[0])?.kind === "directory") {
                    preload(path ? `${path}/${keys[0]}` : keys[0]);
                  }
                }}
                onSort={next => update({ direction: next.direction })}
                onOpen={key => openFolder(key, snapshot)}
              />
            </CommandScope>
          </WindowContent>
        </Body>
      </WindowFrame>
    </CommandWindow>
  );
};

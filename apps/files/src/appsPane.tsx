import { useMemo, type FC } from "react";
import { useCommandHandler } from "@rouge-kit/commands";
import { Column, Icon, IconGrid, Row, Table, type TableColumn, type TableSort } from "@rouge-kit/components";
import { appWindow, circleAlert } from "@rouge-kit/icons";
import { t, useLocale } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { AppMenu } from "./appMenu.tsx";
import { MoveToTrash, Open } from "./commands.ts";
import type { AppEntry, AppQuestion, AppsPlaceController } from "./useAppsPlace.ts";
import { useWindowState } from "./useWindowState.ts";
import type { FilesView } from "./windowState.ts";

//
// Constants.
//

// The window keeps the app's id. A menu must close when the record it is about goes.
const rowKey = (app: AppEntry) => `${app.id}:${app.revision}`;
const appName = (app: AppEntry) => app.name;
const appIcon = (app: AppEntry) => ({ icon: app.icon });
const noGlyph = () => appWindow;
const isAbsent = (app: AppEntry) => !app.isInstalled;

const COLUMNS: readonly TableColumn<AppEntry>[] = [
  { id: "name", title: t`Name`, value: appName, isSortable: true, app: appIcon },
  {
    id: "status", title: t`Status`, width: 170,
    value: app => app.isInstalled ? t.string`Installed` : t.string`Uninstalled · Data kept`,
  },
  {
    id: "size", title: t`App Data`, width: 106, isNumeric: true,
    value: app => app.hasData === false ? t.string`No data yet` : app.size ?? t.string`Unknown`,
  },
];

//
// Props.
//

interface AppsPaneProps {
  readonly apps: AppsPlaceController;
  readonly view: FilesView;
  readonly search: string;
  readonly sort: TableSort;
  readonly testID: string;
  readonly onSort: (sort: TableSort) => void;
}

//
// Style.
//

const Notice = tiwi(Row)`
  shrink-0
  mx-3
  my-2
  gap-3
  items-center
  p-3
  bg-notice-fill
  border
  border-notice-line
  rounded-lg
  text-warning
`;

const Details = tiwi(Column)`
  flex-1
  gap-1
`;

const Outcome = tiwi.text`
  text-sm
  text-primary-solid
  font-semibold
  whitespace-normal
`;

const Explanation = tiwi.text`
  text-sm
  text-primary-solid
  whitespace-normal
`;

const Feedback = tiwi.text`
  shrink-0
  px-4
  pb-2
  text-sm
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const AppsPane: FC<AppsPaneProps> = props => {
  const { apps, view, search, sort, testID, onSort } = props;
  const window = useWindowState();
  const { language } = useLocale();
  const { entries, isGroupedByStatus, message, deletionFailure: failed } = apps;
  const rows = useMemo(() => {
    const order = new Intl.Collator(language, { numeric: true, sensitivity: "base" });
    const needle = search.toLocaleLowerCase();
    const sign = sort.direction === "ascending" ? 1 : -1;
    return entries.filter(app => app.name.toLocaleLowerCase().includes(needle)).sort((a, b) => {
      if (isGroupedByStatus && a.isInstalled !== b.isInstalled) {
        return a.isInstalled ? -1 : 1;
      }
      return sign * order.compare(a.name, b.name);
    });
  }, [entries, isGroupedByStatus, search, sort.direction, language]);
  const current = rows.find(app => app.id === window.state.selected[0]);
  const appFor = (keys: readonly string[]) => keys.length === 1 ? rows.find(app => rowKey(app) === keys[0]) : undefined;
  const select = (keys: readonly string[]) => {
    const app = appFor(keys);
    window.update({ selected: app ? [app.id] : [] });
  };
  const act = (app: AppEntry, question: AppQuestion | "open") => {
    if (question !== "open") {
      apps.ask(app, question);
    } else if (app.isInstalled) {
      apps.act(app, "open");
    } else {
      apps.ask(app, "reinstall");
    }
  };
  useCommandHandler(Open, () => current && act(current, "open"), { isEnabled: !!current });
  useCommandHandler(MoveToTrash, () => current && apps.ask(current, "remove"), {
    isEnabled: !!current && current.isInstalled && !current.isSystemApp,
  });

  return (
    <>
      <AppMenu testID={`${testID}-actions`} appFor={appFor} onAction={act}>
        {view === "icons" ? (
          <IconGrid
            label={t`Apps`}
            items={rows}
            itemKey={rowKey}
            title={appName}
            icon={noGlyph}
            app={appIcon}
            isAbsent={isAbsent}
            iconSize={96}
            selectionMode="single"
            selected={current ? [rowKey(current)] : []}
            reveal={current && rowKey(current)}
            emptyText={t`No matches`}
            shouldAutoFocus
            testID={testID}
            onSelectionChange={select}
            onOpen={keys => {
              const app = appFor(keys);
              if (app) {
                act(app, "open");
              }
            }}
          />
        ) : (
          <Table
            label={t`Apps`}
            rows={rows}
            rowKey={rowKey}
            columns={COLUMNS}
            isAbsent={isAbsent}
            selectionMode="single"
            selected={current ? [rowKey(current)] : []}
            sort={sort}
            reveal={current && rowKey(current)}
            emptyText={t`No matches`}
            shouldAutoFocus
            shouldBounce
            testID={testID}
            onSelectionChange={select}
            onSort={onSort}
            onOpen={keys => {
              const app = appFor(keys);
              if (app) {
                act(app, "open");
              }
            }}
          />
        )}
      </AppMenu>
      {failed ? (
        <Notice role="status" testID={`${testID}-data-kept`}>
          <Icon icon={circleAlert} size={20} />
          <Details role="none">
            <Outcome>{t`“${failed.name}” was removed, but its data couldn’t be deleted.`}</Outcome>
            <Explanation>
              {failed.size ? t`Preview only. ${failed.size} of data and settings remain on this device.`
                : t`Preview only. Data and settings remain on this device.`}
            </Explanation>
          </Details>
        </Notice>
      ) : message ? <Feedback role="status">{message}</Feedback> : undefined}
    </>
  );
};

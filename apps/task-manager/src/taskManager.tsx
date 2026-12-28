// Task Manager (T506). The live list is read-only. Only the canvas can remove its generated rows.
import { useEffect, useMemo, useRef, useState, type FC } from "react";
import {
  CloseWindow, CommandWindow, defineShortcuts, Quit, role, STANDARD_SHORTCUTS, useCommandRegistry, type MenuBarMenu,
} from "@rouge-kit/commands";
import {
  Button, Column, Dialog, SearchField, Table, Toolbar, ToolbarGroup, ToolbarTitle, WindowContent, WindowFrame,
  type TableColumn,
} from "@rouge-kit/components";
import { clock } from "@rouge-kit/icons";
import { currentLanguage, formatTime, languageTag, plural, t, Tr } from "@rouge-kit/intl";
import { native, Window, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { isolated } from "@rouge-kit/system";
import { type RunningApp } from "./useRunningApps.ts";
import { useTaskManager, type Launch } from "./useTaskManager.ts";
import { useTaskManagerWindow, type WindowState } from "./useTaskManagerWindow.ts";

//
// Types.
//

interface ActivityRow extends RunningApp {
  readonly key: string;
  readonly launches: readonly Launch[];
  readonly started?: string;
  readonly children?: readonly ActivityRow[];
}

//
// Constants.
//

const LANGUAGE = languageTag(currentLanguage());
const NAMES = new Intl.Collator(LANGUAGE, { numeric: true, sensitivity: "base" });
const CPU = new Intl.NumberFormat(LANGUAGE, { style: "percent", minimumFractionDigits: 1, maximumFractionDigits: 1 });
const MEMORY = new Intl.NumberFormat(LANGUAGE, { style: "unit", unit: "megabyte", maximumFractionDigits: 1 });
const rowKey = (row: ActivityRow) => row.key;
const childRows = (row: ActivityRow) => row.children;

// These commands close Task Manager itself, regardless of the table's selection.
const KEYMAP = defineShortcuts([CloseWindow, Quit], {
  "window.close": STANDARD_SHORTCUTS["window.close"],
  "app.quit": STANDARD_SHORTCUTS["app.quit"],
});
const MENUS: readonly MenuBarMenu[] = [
  { title: t`Task Manager`, items: [role("quit")] },
  { title: t({ context: "menu title" })`File`, items: [role("close")] },
];
const onClose = () => {};

const COLUMNS: readonly TableColumn<ActivityRow>[] = [
  {
    id: "name", title: t`App`, isSortable: true,
    value: row => {
      const { name } = row.app;
      const { started } = row;
      const count = row.launches.length;
      if (started !== undefined) {
        return t.string`${name} · ${started}`;
      }
      return count > 1 ? t.string`${name} · ${plural(count, { one: "# process", other: "# processes" })}` : isolated(name);
    },
    app: row => row.started === undefined ? row.app : undefined,
    icon: () => clock, isIconFilled: true,
  },
  {
    id: "cpu", title: t`CPU`, width: 84, isNumeric: true, isSortable: true,
    value: row => row.cpu === undefined ? t.string`—` : CPU.format(row.cpu),
  },
  {
    id: "memory", title: t`Memory`, width: 112, isNumeric: true, isSortable: true,
    value: row => row.memoryBytes === undefined ? t.string`—` : MEMORY.format(row.memoryBytes / 1_000_000),
  },
];

//
// Props.
//

export interface TaskManagerProps {
  readonly saved?: WindowState;
  readonly isAppWindow?: boolean;
  readonly testID: string;
}

//
// Style.
//

const Heading = tiwi(Column)`
  grow
  shrink
`;

const SearchBox = tiwi.view`
  w-[106px]
  max-w-[180px]
  grow
  shrink-0
`;

const Activity = tiwi(Column)`
  flex-1
  min-h-0
`;

//
// Component.
//

export const TaskManager: FC<TaskManagerProps> = props => {
  const { saved, isAppWindow, testID } = props;
  const { activity, isSample, quitSample } = useTaskManager();
  const { search, sort, size, setSearch, setSort, keep } = useTaskManagerWindow(saved);
  const registry = useCommandRegistry(KEYMAP, isAppWindow ? MENUS : undefined);
  const table = useRef<HostNode>(null);
  const [expanded, setExpanded] = useState<string[]>(() =>
    isSample && activity.kind === "value" ? activity.value.filter(row => (row.launches?.length ?? 0) > 1)
      .slice(0, 1).map(row => row.app.id) : []);
  const [selection, setSelection] = useState<ActivityRow>();
  const [confirmation, setConfirmation] = useState<ActivityRow>();
  const query = search.trim().toLocaleLowerCase(LANGUAGE);
  const rows = useMemo(() => {
    if (activity.kind !== "value") {
      return [];
    }
    const direction = sort.direction === "ascending" ? 1 : -1;
    const compare = (a: ActivityRow, b: ActivityRow) => {
      // Processes under one name are distinguished by their start times.
      const byName = NAMES.compare(a.app.name, b.app.name) || a.app.id.localeCompare(b.app.id)
        || (a.launches[0]?.startedAt ?? 0) - (b.launches[0]?.startedAt ?? 0) || a.key.localeCompare(b.key);
      if (sort.column === "name") {
        return direction * byName;
      }

      // Keep missing readings below measured values in both directions, including a real zero.
      const left = sort.column === "cpu" ? a.cpu : a.memoryBytes;
      const right = sort.column === "cpu" ? b.cpu : b.memoryBytes;
      if (left === undefined || right === undefined) {
        return Number(left === undefined) - Number(right === undefined) || byName;
      }
      return direction * (left - right) || byName;
    };

    const matches = (name: string) => name.toLocaleLowerCase(LANGUAGE).includes(query);
    return activity.value.filter(row => matches(row.app.name) || row.launches?.some(launch => matches(launch.name)))
      .map(({ app, cpu, memoryBytes, launches = [] }): ActivityRow => ({
        app, cpu, memoryBytes, key: app.id, launches,
        children: launches.length > 1 ? launches.map(launch => {
          const date = launch.startedAt === undefined ? undefined : new Date(launch.startedAt);
          return {
            app: { id: app.id, name: launch.name, icon: undefined },
            cpu: launch.cpu, memoryBytes: launch.memoryBytes, key: `${app.id}/${launch.id}`,
            launches: [launch], started: date && Number.isFinite(date.getTime()) ? formatTime(date) : t.string`—`,
          };
        }).sort(compare) : undefined,
      })).sort(compare);
  }, [activity, query, sort]);

  const findRow = (key: string | undefined) => {
    for (const row of rows) {
      if (row.key === key) {
        return row;
      }
      if (row.children && expanded.includes(row.key)) {
        const child = row.children.find(process => process.key === key);
        if (child) {
          return child;
        }
      }
    }
    return undefined;
  };

  // Revalidate the original launch IDs even when the app name and totals are unchanged.
  const shown = selection && findRow(selection.key);
  const selected = selection && shown && shown.launches.length === selection.launches.length &&
    shown.launches.every(launch => selection.launches.some(chosen => chosen.id === launch.id)) ? selection : undefined;
  const target = !isAppWindow && isSample && quitSample && selected?.launches.length ? selected : undefined;
  useEffect(() => {
    if (selection && !selected) {
      setSelection(undefined);
    }
    if (confirmation && confirmation !== target) {
      setConfirmation(undefined);
    }
  }, [selection, selected, confirmation, target]);

  const quit = (chosen: ActivityRow) => {
    if (chosen !== target || !quitSample) {
      return;
    }
    quitSample(chosen.app.id, chosen.launches);
    setConfirmation(undefined);
    setSelection(undefined);
    // Both buttons become disabled. Give the table focus in this same update.
    void native.focusFirst(table);
  };

  const title = t`Task Manager`;
  const count = rows.length;
  const subtitle = activity.kind === "unknown" ? t`Loading…`
    : activity.kind === "noService" ? t`Unavailable`
    : query ? t`${plural(count, { one: "# match", other: "# matches" })}`
    : t`${plural(count, { one: "# running app", other: "# running apps" })}`;
  const emptyText = activity.kind === "unknown" ? t`Reading app activity…`
    : activity.kind === "noService" ? t`App activity is unavailable`
    : query ? t`No matching apps` : t`No running apps`;
  const processes = target?.launches.length ?? 0;
  const name = target?.app.name;
  const started = target?.started;
  const quitLabel = started ? t`Quit the ${name} process started at ${started}`
    : processes > 1 ? t`Quit ${plural(processes, { one: "# process", other: "# processes" })} of ${name}`
    : name ? t`Quit ${name}` : t`Quit`;
  const forceLabel = started ? t`Force Quit the ${name} process started at ${started}…`
    : processes > 1 ? t`Force Quit ${plural(processes, { one: "# process", other: "# processes" })} of ${name}…`
    : name ? t`Force Quit ${name}…` : t`Force Quit…`;

  const frame = (
    <WindowFrame
      title={title}
      isAppWindow={isAppWindow}
      layout="unified"
      width={640}
      height={460}
      testID={testID}
      toolbar={
        <Toolbar label={title} testID={`${testID}-toolbar`}>
          <Heading>
            <ToolbarTitle title={title} subtitle={subtitle} testID={`${testID}-title`} />
          </Heading>
          <ToolbarGroup label={t`App Actions`}>
            <Button variant="light" label={quitLabel} isDisabled={!target} testID={`${testID}-quit`}
              onPress={() => {
                if (target && !confirmation) {
                  quit(target);
                }
              }}>
              <Tr>Quit</Tr>
            </Button>
            <Button variant="light" label={forceLabel} isDisabled={!target} testID={`${testID}-force`}
              onPress={() => setConfirmation(target)}>
              <Tr>Force Quit…</Tr>
            </Button>
          </ToolbarGroup>
          <SearchBox>
            <SearchField
              value={search}
              label={t`Search apps`}
              placeholder={t`Find`}
              variant="light"
              isDisabled={activity.kind !== "value"}
              testID={`${testID}-search`}
              onChange={setSearch}
            />
          </SearchBox>
        </Toolbar>
      }
    >
      <WindowContent isAlone testID={`${testID}-content`}>
        <Activity ref={table} role="none">
          <Table
            label={t`Running apps`}
            rows={rows}
            rowKey={rowKey}
            columns={COLUMNS}
            childRows={childRows}
            expanded={expanded}
            selectionMode="single"
            selected={selected ? [selected.key] : []}
            sort={sort}
            emptyText={emptyText}
            shouldBounce
            shouldAutoFocus
            contentKey={query}
            testID={`${testID}-table`}
            onSelectionChange={([key]) => setSelection(findRow(key))}
            onExpandedChange={keys => {
              setExpanded(keys);
              // Table first selects the closing parent. Never widen Quit from a hidden process to its group.
              if (selected && selected.key !== selected.app.id && !keys.includes(selected.app.id)) {
                setSelection(undefined);
              }
            }}
            onSort={setSort}
          />
        </Activity>
      </WindowContent>
      {confirmation && confirmation === target ? (
        <Dialog
          title={started ? t`Force Quit Process?` : t`Force Quit App?`}
          description={started
            ? t`The “${name}” process started at ${started} will close immediately. Unsaved work in this process will be lost.`
            : processes > 1
              ? t`${plural(processes, { one: "# process", other: "# processes" })} of “${name}” will close immediately. Unsaved work in these processes will be lost.`
              : t`“${name}” will close immediately. Unsaved work in this app will be lost.`}
          confirmLabel={t`Force Quit`}
          isDestructive
          testID={`${testID}-confirm`}
          onConfirm={() => quit(confirmation)}
          onCancel={() => setConfirmation(undefined)}
        />
      ) : undefined}
    </WindowFrame>
  );
  return isAppWindow ? (
    <Window title={title} isLoading={activity.kind === "unknown"} initialSize={size} onClose={onClose} onResizeEnd={keep}>
      <CommandWindow registry={registry}>{frame}</CommandWindow>
    </Window>
  ) : frame;
};

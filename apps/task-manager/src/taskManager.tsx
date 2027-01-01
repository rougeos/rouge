// Task Manager (T506, T2544). Resource readings come from the desktop.
import { useLayoutEffect, useMemo, useRef, useState, type FC } from "react";
import {
  CloseWindow, command, CommandWindow, Copy, Cut, defineShortcuts, item, Paste, Quit, Redo, role, SelectAll, separator,
  STANDARD_ALTERNATES, STANDARD_SHORTCUTS, Undo, useCommandRegistry, type MenuBarMenu,
} from "@rouge-kit/commands";
import {
  Button, Column, Dialog, SearchField, Table, Toolbar, ToolbarGroup, ToolbarTitle, WindowContent, WindowFrame,
  type TableColumn,
} from "@rouge-kit/components";
import { clock } from "@rouge-kit/icons";
import { currentLanguage, formatTime, languageTag, plural, searchKey, t, Tr, useLocale } from "@rouge-kit/intl";
import { native, Window, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { isolated } from "@rouge-kit/system";
import { type RunningApp } from "./useRunningApps.ts";
import { growsFrom, includesLaunches, sameLaunches, useTaskManager, type Launch, type TaskManagerActions } from "./useTaskManager.ts";
import { useTaskManagerWindow, type WindowState } from "./useTaskManagerWindow.ts";

//
// Types.
//

interface ActivityRow extends RunningApp {
  readonly key: string;
  readonly launches: readonly Launch[];
  readonly isLaunchUnsure?: boolean;
  readonly started?: string;
  readonly children?: readonly ActivityRow[];
}

interface PickedRow extends ActivityRow {
  /** When the person pressed it, in milliseconds since 1970. */
  readonly pickedAt: number;
}

//
// Constants.
//

// Made for each language as it is first asked for, so that a change is followed.
const FORMATS = new Map<string, ReturnType<typeof formatsFor>>();
const formatsFor = (language: string) => ({
  names: new Intl.Collator(language, { numeric: true, sensitivity: "base" }),
  cpu: new Intl.NumberFormat(language, { style: "percent", minimumFractionDigits: 1, maximumFractionDigits: 1 }),
  memory: new Intl.NumberFormat(language, { style: "unit", unit: "megabyte", maximumFractionDigits: 1 }),
});
function formats() {
  const language = languageTag(currentLanguage());
  const made = FORMATS.get(language) ?? formatsFor(language);
  FORMATS.set(language, made);
  return made;
}
const memoryText = (bytes: number) => formats().memory.format(bytes / 1_000_000);
const rowKey = (row: ActivityRow) => row.key;
const childRows = (row: ActivityRow) => row.children;

// These commands close Task Manager itself, regardless of the table's selection.
const Find = command("edit.find", { title: t`Find` });
const KEYMAP = defineShortcuts([Find, Undo, Redo, Cut, Copy, Paste, SelectAll, CloseWindow, Quit], {
  "edit.find": "Mod+F",
  "edit.undo": STANDARD_SHORTCUTS["edit.undo"],
  "edit.redo": STANDARD_SHORTCUTS["edit.redo"],
  "edit.cut": STANDARD_SHORTCUTS["edit.cut"],
  "edit.copy": STANDARD_SHORTCUTS["edit.copy"],
  "edit.paste": STANDARD_SHORTCUTS["edit.paste"],
  "edit.selectAll": STANDARD_SHORTCUTS["edit.selectAll"],
  "window.close": STANDARD_SHORTCUTS["window.close"],
  "app.quit": STANDARD_SHORTCUTS["app.quit"],
}, {
  "edit.redo": STANDARD_ALTERNATES["edit.redo"],
});
const MENUS: readonly MenuBarMenu[] = [
  { title: t`Task Manager`, items: [role("quit")] },
  { title: t({ context: "menu title" })`File`, items: [role("close")] },
  {
    title: t({ context: "menu title" })`Edit`,
    items: [
      role("undo"), role("redo"), separator, role("cut"), role("copy"), role("paste"), role("selectAll"), separator,
      item(Find),
    ],
  },
];
const onClose = () => {};

const COLUMNS: readonly TableColumn<ActivityRow>[] = [
  {
    id: "name", title: t`App`, isSortable: true,
    value: row => {
      const { name } = row.app;
      const { started } = row;
      const count = row.isLaunchUnsure ? 0 : row.launches.length;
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
    value: row => row.cpu === undefined ? t.string`—` : formats().cpu.format(row.cpu),
  },
  {
    id: "memory", title: t`Memory`, width: 112, isNumeric: true, isSortable: true,
    value: row => row.memoryBytes === undefined ? t.string`—` : memoryText(row.memoryBytes),
  },
];

//
// Props.
//

export interface TaskManagerProps {
  readonly saved?: WindowState;
  readonly actions?: TaskManagerActions;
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

const Notice = tiwi.text`
  px-3
  py-2
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const TaskManager: FC<TaskManagerProps> = props => {
  const { saved, actions, isAppWindow, testID } = props;
  const { activity, isSample, request, onQuit, clearRequest } = useTaskManager(isAppWindow ? actions : undefined);
  const { search, sort, size, setSearch, setSort, keep } = useTaskManagerWindow(saved);
  const registry = useCommandRegistry(KEYMAP, isAppWindow ? MENUS : undefined);
  const table = useRef<HostNode>(null);
  const [expanded, setExpanded] = useState<string[]>(() =>
    isSample && activity.kind === "value" ? activity.value.filter(row => (row.launches?.length ?? 0) > 1)
      .slice(0, 1).map(row => row.app.id) : []);
  const [selection, setSelection] = useState<PickedRow>();
  const [hasAskedToQuit, setHasAskedToQuit] = useState(false);
  const [isFollowingQuit, setIsFollowingQuit] = useState(false);
  const [confirmation, setConfirmation] = useState<ActivityRow>();
  const active = useRef<() => void>(undefined);
  const [hasChanged, setHasChanged] = useState(false);
  const [heldOrder, setHeldOrder] = useState<ReadonlyMap<string, number>>();
  const resume = useRef<ReturnType<typeof setTimeout>>(undefined);
  const { language } = useLocale();
  const query = searchKey(search.trim());
  const rows = useMemo(() => {
    if (activity.kind !== "value") {
      return [];
    }
    const direction = sort.direction === "ascending" ? 1 : -1;
    const isCPU = sort.column === "cpu";
    const { names, cpu: percent } = formats();
    const format = isCPU ? percent.format : memoryText;
    const compare = (a: ActivityRow, b: ActivityRow) => {
      // Processes under one name are distinguished by their start times.
      const byName = names.compare(a.app.name, b.app.name) || a.app.id.localeCompare(b.app.id)
        || (a.launches[0]?.startedAt ?? 0) - (b.launches[0]?.startedAt ?? 0) || a.key.localeCompare(b.key);
      if (sort.column === "name") {
        return direction * byName;
      }

      if (heldOrder) {
        const order = (heldOrder.get(a.key) ?? heldOrder.size) - (heldOrder.get(b.key) ?? heldOrder.size);
        if (order) {
          return order;
        }
      }

      // Keep missing readings below measured values in both directions, including a real zero.
      const left = isCPU ? a.cpu : a.memoryBytes;
      const right = isCPU ? b.cpu : b.memoryBytes;
      if (left === undefined || right === undefined) {
        return Number(left === undefined) - Number(right === undefined) || byName;
      }
      // Only readings less than a displayed tenth apart can round to the same text.
      const difference = left - right;
      if (!difference || (Math.abs(difference) < (isCPU ? 0.001 : 100_000) && format(left) === format(right))) {
        return byName;
      }
      return direction * difference;
    };

    const matches = (name: string) => searchKey(name).includes(query);
    return activity.value.filter(row => matches(row.app.name) || (!row.isLaunchUnsure && row.launches?.some(launch => matches(launch.name))))
      .map(({ app, cpu, memoryBytes, launches = [], isLaunchUnsure }): ActivityRow => ({
        app, cpu, memoryBytes, key: app.id, launches, isLaunchUnsure,
        children: !isLaunchUnsure && launches.length > 1 ? launches.map(launch => {
          const date = launch.startedAt === undefined ? undefined : new Date(launch.startedAt);
          return {
            app: { id: app.id, name: launch.name, icon: undefined },
            cpu: launch.cpu, memoryBytes: launch.memoryBytes, key: `${app.id}/${launch.id}`,
            launches: [launch], started: date && Number.isFinite(date.getTime()) ? formatTime(date) : t.string`—`,
          };
        }).sort(compare) : undefined,
      })).sort(compare);
  }, [activity, query, sort, heldOrder, language]);

  // Keep a click target steady while aiming. Save only positions so exits, readings
  // and the launch IDs checked before quitting always come from the live rows.
  const releaseOrder = () => {
    clearTimeout(resume.current);
    resume.current = undefined;
    setHeldOrder(undefined);
  };
  const holdOrder = () => {
    if (sort.column === "name") {
      return;
    }
    if (resume.current === undefined) {
      const all = rows.flatMap(row => [row, ...(row.children ?? [])]);
      setHeldOrder(new Map(all.map((row, index) => [row.key, index])));
    }
    clearTimeout(resume.current);
    resume.current = setTimeout(releaseOrder, 500);
  };
  useLayoutEffect(() => () => clearTimeout(resume.current), []);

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
  let selected = selection && shown && shown.isLaunchUnsure === selection.isLaunchUnsure
    && sameLaunches(shown.launches, selection.launches) ? selection : undefined;
  // While an app starts, more becomes known of the launches that were picked. Take that in, but never
  // under an open question. An empty pick names no run, so it takes only runs older than the press.
  if (!selected && !confirmation && selection && shown?.launches.length) {
    const isFirstTold = !selection.launches.length && shown.launches.every(({ startedAt }) =>
      startedAt !== undefined && startedAt <= selection.pickedAt);
    const hasGrown = !shown.isLaunchUnsure && !selection.isLaunchUnsure && growsFrom(shown.launches, selection.launches);
    if (isFirstTold || hasGrown) {
      selected = { ...shown, pickedAt: selection.pickedAt };
    }
  }
  // Copies can exit before Quit replies. Keep only a shrinking group of the
  // same launches, so a departed copy cannot rejoin the selection later.
  if (isFollowingQuit && !confirmation && request && selection && shown && !shown.isLaunchUnsure
    && ["asking", "asked", "askedToClose", "partial", "kept", "stillOpen", "notAnswering", "groupNotAnswering"].includes(request.status)
    && shown.launches.length > 0 && shown.launches.length < selection.launches.length
    && includesLaunches(selection.launches, shown.launches)) {
    selected = { ...shown, pickedAt: selection.pickedAt };
  }
  const isPending = request?.status === "asking" || request?.status === "forcing";
  const target = !isPending && onQuit && selected?.launches.length ? selected : undefined;
  const quit = () => {
    // A queued press from a canceled dialog cannot confirm a later one.
    if (!target || !onQuit || active.current !== quit) {
      return;
    }
    active.current = undefined;
    const isGroup = target.key === target.app.id;
    setHasAskedToQuit(true);
    setIsFollowingQuit(!confirmation && isGroup && !target.isLaunchUnsure && target.launches.length > 1);
    onQuit({ app: target.app, launches: target.launches, isGroup }, confirmation ? "force" : "quit");
    setConfirmation(undefined);
    void native.focusFirst(table);
  };
  useLayoutEffect(() => {
    active.current = quit;
    if (selection !== selected) {
      // Say why a pick was let go while its app is still listed. After the person's own Quit or Force
      // Quit, what that request says stands.
      if (selection && !selected && !hasAskedToQuit
        && rows.some(row => row.app.id === selection.app.id && row.launches.length)) {
        setHasChanged(true);
      }
      setSelection(selected);
    }
    if (confirmation && confirmation !== target) {
      setConfirmation(undefined);
      setHasChanged(true);
    }
    return () => { active.current = undefined; };
  });

  const title = t`Task Manager`;
  const count = rows.length;
  const subtitle = activity.kind === "unknown" ? t`Loading…`
    : activity.kind === "noService" ? t`Unavailable`
    : query ? t`${plural(count, { one: "# match", other: "# matches" })}`
    : t`${plural(count, { one: "# running app", other: "# running apps" })}`;
  const emptyText = activity.kind === "unknown" ? t`Reading app activity…`
    : activity.kind === "noService" ? t`App activity is unavailable`
    : query ? t`No matching apps` : t`No running apps`;
  const processes = target?.isLaunchUnsure ? 0 : target?.launches.length ?? 0;
  const name = target?.app.name;
  const started = target?.started;
  const quitLabel = started ? t`Quit the ${name} process started at ${started}`
    : processes > 1 ? t`Quit ${plural(processes, { one: "# process", other: "# processes" })} of ${name}`
    : name ? t`Quit ${name}` : t`Quit`;
  const forceLabel = started ? t`Force Quit the ${name} process started at ${started}…`
    : processes > 1 ? t`Force Quit ${plural(processes, { one: "# process", other: "# processes" })} of ${name}…`
    : name ? t`Force Quit ${name}…` : t`Force Quit…`;
  const status = hasChanged || request?.status === "changed" ? t`The selected processes changed. Select the app again.`
    : request?.status === "asking" ? t`Asking “${request.name}” to quit…`
    : request?.status === "forcing" ? t`Stopping “${request.name}”…`
    : request?.status === "askedToClose" ? t`Asked “${request.name}” to close its windows. It stays ready in the background.`
    : request?.status === "asked" ? t`Asked “${request.name}” to quit. It may need you to save your work.`
    : request?.status === "kept" ? t`“${request.name}” is still open. It may be saving your work.`
    : request?.status === "stillOpen" ? t`“${request.name}” is still open.`
    : request?.status === "notAnswering" ? t`“${request.name}” is not responding. You can choose Force Quit.`
    : request?.status === "groupNotAnswering" ? t`At least one “${request.name}” process is not responding. Force Quit stops all selected processes.`
    : request?.status === "noWindowsToClose" ? t`“${request.name}” has no windows to close.`
    : request?.status === "noWindow" ? t`Couldn’t ask “${request.name}” to quit.`
    : request?.status === "gone" ? t`The selected processes of “${request.name}” are no longer running.`
    : request?.status === "refused" ? t`The desktop refused to quit “${request.name}”.`
    : request?.status === "unavailable" ? t`Couldn’t send the quit request for “${request.name}”.`
    : request?.status === "unknown" ? t`The desktop didn’t confirm whether “${request.name}” quit.`
    : request?.status === "partial" ? t`Some processes of “${request.name}” may still be running.`
    : undefined;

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
                  quit();
                }
              }}>
              <Tr>Quit</Tr>
            </Button>
            <Button variant="light" label={forceLabel} isDisabled={!target} testID={`${testID}-force`}
              onPress={() => {
                if (target && active.current === quit && !confirmation) {
                  active.current = undefined;
                  setIsFollowingQuit(false);
                  setConfirmation(target);
                }
              }}>
              <Tr>Force Quit…</Tr>
            </Button>
          </ToolbarGroup>
          <SearchBox>
            <SearchField
              value={search}
              label={t`Search apps`}
              placeholder={t`Find`}
              variant="light"
              findCommand={isAppWindow && !(confirmation && confirmation === target) ? Find : undefined}
              isDisabled={activity.kind !== "value"}
              testID={`${testID}-search`}
              onChange={text => {
                releaseOrder();
                setSearch(text);
              }}
            />
          </SearchBox>
        </Toolbar>
      }
    >
      <WindowContent isAlone testID={`${testID}-content`}>
        <Activity
          ref={table}
          role="none"
          onHoverChange={isOver => {
            if (!isOver) {
              releaseOrder();
            }
          }}
          onPointerMove={holdOrder}
        >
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
            onSelectionChange={([key]) => {
              setHasChanged(false);
              setIsFollowingQuit(false);
              setHasAskedToQuit(false);
              clearRequest?.();
              const row = findRow(key);
              setSelection(row && { ...row, pickedAt: Date.now() });
            }}
            onExpandedChange={keys => {
              setExpanded(keys);
              // Table first selects the closing parent. Never widen Quit from a hidden process to its group.
              if (selected && selected.key !== selected.app.id && !keys.includes(selected.app.id)) {
                setSelection(undefined);
              }
            }}
            onSort={order => {
              releaseOrder();
              setSort(order);
            }}
          />
        </Activity>
        {status && <Notice role="status" testID={`${testID}-status`}>{status}</Notice>}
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
          loss="chosen"
          testID={`${testID}-confirm`}
          onConfirm={quit}
          onCancel={() => {
            active.current = undefined;
            setConfirmation(undefined);
          }}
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

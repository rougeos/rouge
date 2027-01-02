// T507. Keep terminal hooks above the split view, which shows just one tab.
import { useCallback, useContext, useLayoutEffect, useRef, useState, type FC } from "react";
import { CloseWindow, Copy, Paste, SelectAll, useCommand, useCommandHandler } from "@rouge-kit/commands";
import {
  Button, Column, CommandContextMenu, Icon, IconButton, JoinedButtons, Menu, Pressable, Row, SplitView, Tabs, Toolbar,
  WindowContent, WindowFrame, useMetrics, type MenuEntry, type SplitViewPane,
} from "@rouge-kit/components";
import { chevronDown, columns2, plus, rows2, server, terminal, x } from "@rouge-kit/icons";
import { t, Tr, useLocale } from "@rouge-kit/intl";
import { useViewSize, WindowActionsContext, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { isolated } from "@rouge-kit/system";
import {
  ClearHistory, Close, EDIT_ITEMS, EDIT_TITLE, NewSession, NewTab, Refresh, SelectPaneAbove, SelectPaneBelow,
  SelectPaneLeft, SelectPaneRight, SHOW_TABS, ShowNextTab, ShowPreviousTab, SplitBelow, SplitRight,
} from "./commands.ts";
import { Connection, type OpenShell } from "./connection.tsx";
import {
  defaultWidth, fromWidths, keyOf, keepPanes, leastWidth, newTab, paneAcross, paneAlong, paneAtEdge, panesOf, reconcile, resized,
  sharesOf, single, split, type Layout, type Tab, type WorkspaceSession,
} from "./layout.ts";
import { SessionPicker } from "./sessionPicker.tsx";
import type { Session } from "./sessions.ts";
import { Shell } from "./shell.tsx";
import { useSessions, type Service } from "./useSessions.ts";
import type { WindowState } from "./windowState.ts";

//
// Constants.
//

const CLOSE_PANE = t`Close Pane`;
const CLOSE_TAB = t`Close Tab`;
const PREVIOUS_TAB = t`Show Previous Tab`;
const NEXT_TAB = t`Show Next Tab`;
// What split columns leave at the window's sides, in points: `ps-2 pe-0.5` of Columns.
const COLUMNS_INSET = 10;

//
// Props.
//

interface WorkspaceProps {
  readonly service: Service | undefined;
  readonly saved: WindowState;
  readonly defaultLayout?: Layout;
  readonly isInitiallyOpen?: boolean;
}

//
// Style.
//

// Around the columns, to know their room. Split, the window's insets are here (COLUMNS_INSET) and in
// no column, so that columns of equal shares have equal cards (T3163).
const Columns = tiwi(Column)`
  w-full
  h-full
  min-h-0

  ${{
    split: "ps-2 pe-0.5",
  }}
`;

const Reopen = tiwi(Column)`
  w-full
  h-full
  items-center
  justify-center
`;

const SessionButton = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-center
  gap-2
  px-2
  max-w-[192px]
  corner-continuous
  text-primary
  active:bg-fill-3
  open:bg-fill-3
  focus-visible:ring-2
  ring-focus-ring
`;

const SessionTitle = tiwi(Column)`
  min-w-0
  shrink
  justify-center
`;

const EnvironmentName = tiwi.text`
  text-[11px]
  leading-[12px]
  font-semibold
  text-primary
  truncate-fade
`;

const SessionName = tiwi.text`
  text-[10px]
  leading-[12px]
  text-secondary-material
  truncate-fade
`;

const Stack = tiwi(Column)`
  flex-1
  min-h-0
  gap-2

  ${{
    split: "pb-2 -me-0.5",
  }}
`;

const Pane = tiwi(Column)`
  flex-1
  min-h-0
  overflow-hidden
  rounded-window-card
  corner-continuous
  bg-window-content

  ${{
    selected: `
      ring-1
      ring-inset
      ring-accent
      dark:ring-focus-ring
    `,
  }}
`;

const Warning = tiwi(Row)`
  items-center
  px-3
  py-2
  gap-2
`;

const Notice = tiwi.text`
  grow
  whitespace-normal
  text-sm
  text-secondary
`;

//
// Component.
//

export const Workspace: FC<WorkspaceProps> = props => {
  const { service, saved, defaultLayout, isInitiallyOpen } = props;
  const [layout, setLayout] = useState<Layout>(defaultLayout ?? { sessions: [] });
  const [isClosed, setClosed] = useState(false);
  const [isMissing, setMissing] = useState(false);
  // Another shell was chosen since the press. The ref is for the wait's end, long after that render.
  const [isAway, setAway] = useState(false);
  const latestAway = useRef(false);
  const [shells, setShells] = useState(new Map<string, OpenShell>());
  const [attempts, setAttempts] = useState(new Map<string, number>());
  const latest = useRef(saved?.layout ?? layout);
  const [focusRequest, setFocusRequest] = useState(0);
  // The arrow keys are walking the row of tabs: the shells they show leave the keyboard there.
  const [isInTabs, setInTabs] = useState(false);
  const keyboardAt = useRef<"shell" | "menuButton">("shell");
  const isMenuFromShell = useRef(false);
  // The shell whose context menu is open.
  const menuPane = useRef<string | undefined>(undefined);
  const metrics = useMetrics("large");
  const { environments, download, problem, isBusy, isStarting, isDeveloperModeOn, refresh, create, acknowledge, save } = useSessions(service, saved, (hosts, canSelectFirst) => {
    const previous = latest.current;
    const next = reconcile(previous, hosts, canSelectFirst);
    const old = previous.sessions.find(item => item.id === previous.selected);
    const restored = next.sessions.find(item => item.id === next.selected);
    setMissing(!!old && (!restored || panesOf(restored).length < panesOf(old).length));
    // A successful refresh can retry a failed attachment. Never replace a healthy terminal.
    setAttempts(before => {
      const after = new Map(before);
      shells.forEach((shell, key) => {
        if (shell.status) {
          after.set(key, (after.get(key) ?? 0) + 1);
        }
      });
      return after;
    });
    change(next);
  }, () => {
    // What was kept has ended, all of it: the new shell takes its place, and nothing is amiss.
    setMissing(false);
    return expectSession();
  });
  const { sessions, selected } = layout;
  const isDownloading = download?.state === "fetching";
  // A download or its failure never takes the window back from a shell that was chosen meanwhile.
  const isDownloadInFront = !!download && !isAway && environments.some(item => item.id === download.environment);
  const session = isDownloadInFront ? undefined : sessions.find(item => item.id === selected);
  const host = environments.find(item => item.id === session?.environment);
  const tab = session?.tabs.find(item => item.id === session.activeTab);
  const hasSplit = !!tab && (tab.columns.length > 1 || tab.columns[0].panes.length > 1);
  // A list read on the way back can leave out the environment of the tab in front. The tab is kept.
  const isGone = !!session && !host && !isBusy;
  const canCreate = !isBusy && !isDownloading && problem !== "uncertainUnavailable";
  const active = tab && host ? shells.get(keyOf({ environment: host.id, session: tab.activePane })) : undefined;

  // Attach only after visiting a workspace. Continue reading all of its panes while other
  // tabs or sessions are in front. Closing a tab removes these keys and detaches its shells.
  const [open, setOpen] = useState(() => new Set(session ? panesOf(session).map(keyOf) : []));
  const register = useCallback((pair: Session, data: OpenShell | undefined) => {
    setShells(current => {
      const next = new Map(current);
      if (data) {
        next.set(keyOf(pair), data);
      } else {
        next.delete(keyOf(pair));
      }
      return next;
    });
  }, []);

  function change(next: Layout, closed: readonly Session[] = []) {
    latest.current = next;
    setLayout(next);
    const current = next.sessions.find(item => item.id === next.selected);
    const available = new Set(next.sessions.flatMap(panesOf).map(keyOf));
    setOpen(before => {
      const retained = new Set([...before].filter(key => available.has(key)));
      closed.forEach(pair => retained.delete(keyOf(pair)));
      if (current) {
        panesOf(current).forEach(pair => retained.add(keyOf(pair)));
      }
      return retained;
    });
    save(next);
  }

  function update(next: WorkspaceSession, closed: readonly Session[] = []) {
    change({
      selected: next.id,
      sessions: [...sessions.map(item => item === session ? next : item), ...closed.map(pair => single(pair))],
    }, closed);
  }

  function updateTab(next: Tab) {
    if (session) {
      update({ ...session, tabs: session.tabs.map(item => item.id === next.id ? next : item) });
    }
  }

  function closePanes(closed: readonly Session[], nextTab?: string) {
    if (!session || isBusy) {
      return;
    }
    const next = keepPanes({ ...session, activeTab: nextTab ?? session.activeTab }, pair => !closed.includes(pair));
    if (next) {
      setInTabs(false);
      update(next, closed);
    }
  }

  function focusShell() {
    setInTabs(false);
    setFocusRequest(request => request + 1);
  }

  function closeActivePane() {
    if (session) {
      closePanes(panesOf(session).filter(pair => pair.session === tab?.activePane));
    }
  }

  // The tab beside it is shown where the closed one was in front.
  function closeTab(id: string, next: string) {
    const closing = session?.tabs.find(item => item.id === id);
    if (closing && tab) {
      closePanes(closing.columns.flatMap(column => column.panes), tab.id === id ? next : tab.id);
      // From the pointer or a key, the keyboard goes on in the shell, as in other terminals.
      focusShell();
    }
  }

  // The menu gives the keyboard back to its button. A pointer opened it from a shell.
  function returnFromMenu(isOpen: boolean) {
    if (isOpen) {
      isMenuFromShell.current = keyboardAt.current === "shell";
    } else if (isMenuFromShell.current) {
      isMenuFromShell.current = false;
      focusShell();
    }
  }

  function lookAway(value: boolean) {
    latestAway.current = value;
    setAway(value);
  }

  // A shell that arrives after another one was chosen waits in the menu.
  function addSession(pair: Session) {
    const created = single(pair);
    const sessions = [...latest.current.sessions, created];
    if (latestAway.current) {
      change({ ...latest.current, sessions });
    } else {
      setMissing(false);
      setInTabs(false);
      change({ sessions, selected: created.id });
    }
  }

  // What a press for a new session does before it asks. Returns what takes the shell.
  function expectSession() {
    // Closing the window before NewSession answers can also leave an unnamed shell.
    if (!latest.current.selected) {
      const pending = { ...latest.current, needsChoice: true };
      latest.current = pending;
      save(pending);
    }
    lookAway(false);
    return addSession;
  }

  function start(id: string) {
    if (canCreate) {
      create(id, expectSession());
    }
  }

  function add(kind: "tab" | "right" | "below") {
    if (!canCreate || !host || !tab || !session) {
      return;
    }
    lookAway(false);
    // The wait for a download can be long: add to the sessions as they are by then.
    create(host.id, pair => {
      const { sessions } = latest.current;
      const target = sessions.find(item => item.id === session.id);
      const into = target?.tabs.find(item => item.id === tab.id);
      if (!target || (kind !== "tab" && !into)) {
        addSession(pair);
        return;
      }
      // Behind another shell, the tab and pane in use stay in use.
      const isBehind = latestAway.current;
      const tabs = kind === "tab" ? [...target.tabs, newTab(pair)] : target.tabs.map(item => item !== into ? item
        : { ...split(item, pair, kind), ...(isBehind && { activePane: item.activePane }) });
      const activeTab = isBehind ? target.activeTab : kind === "tab" ? pair.session : tab.id;
      const next = { ...target, tabs, activeTab };
      const added = sessions.map(item => item === target ? next : item);
      if (!isBehind) {
        setInTabs(false);
      }
      change(isBehind ? { ...latest.current, sessions: added } : { selected: next.id, sessions: added });
    });
  }

  // What Command-W closes now: the pane, its tab, or with nothing left before it the window (T3156).
  // Sessions that are only in the menu do not count: a closed pane becomes one.
  const shownTab = host ? tab : undefined;
  const isLast = !shownTab || (!hasSplit && session!.tabs.length === 1);
  // A shell may be about to arrive beside the only one: the key waits for it.
  const isHeld = isLast && !!shownTab && isBusy;
  const hasCloseKey = !!useCommand(Close).shortcut;
  const actions = useContext(WindowActionsContext);
  const closeWindow = () => service && actions ? actions.close() : setClosed(true);
  function closeStep() {
    if (isLast) {
      closeWindow();
    } else if (hasSplit) {
      closeActivePane();
      focusShell();
    } else {
      const ids = session!.tabs.map(item => item.id);
      const at = ids.indexOf(shownTab.id);
      closeTab(shownTab.id, ids[at + 1] ?? ids[at - 1]);
    }
  }
  // One row says what the key does. With nothing before the window, that row is Close Window.
  useCommandHandler(Close, closeStep, {
    isEnabled: isLast ? !isHeld : !isBusy,
    title: isLast ? undefined : hasSplit ? CLOSE_PANE : CLOSE_TAB,
    isHidden: isHeld || (isLast && !hasCloseKey),
  });
  useCommandHandler(CloseWindow, closeWindow, { isHidden: isLast && !isHeld && hasCloseKey });
  // Left and right are the screen's: what is read from the right has its columns and tabs mirrored.
  const isMirrored = useLocale().direction === "rtl";
  const leftward = isMirrored ? 1 : -1;
  const rightward = isMirrored ? -1 : 1;
  // The pane is the one in use, in its tab, which is shown, and the keyboard goes there.
  function showPane(into: Tab, pane: Session) {
    if (session) {
      const tabs = session.tabs.map(item => item.id === into.id ? { ...item, activePane: pane.session } : item);
      update({ ...session, activeTab: into.id, tabs });
      focusShell();
    }
  }
  // Round from the last tab to the first.
  const tabBeside = (by: -1 | 1) => session!.tabs[(session!.tabs.findIndex(item => item.id === shownTab!.id) + by + session!.tabs.length) % session!.tabs.length];
  const hasTabs = !!shownTab && session!.tabs.length > 1;
  function stepTab(by: -1 | 1) {
    const into = tabBeside(by);
    showPane(into, into.columns.flatMap(column => column.panes).find(pane => pane.session === into.activePane)!);
  }
  // From the column at the edge, on into the tab beside, at its near edge.
  function stepAcross(by: -1 | 1) {
    const pane = paneAcross(shownTab!, by);
    if (pane) {
      showPane(shownTab!, pane);
    } else {
      const into = tabBeside(by);
      showPane(into, paneAtEdge(into, shownTab!, by));
    }
  }
  const canStepAcross = (by: -1 | 1) => !isBusy && !!shownTab && (hasTabs || !!paneAcross(shownTab, by));
  const above = shownTab && paneAlong(shownTab, -1);
  const below = shownTab && paneAlong(shownTab, 1);
  useCommandHandler(SelectPaneAbove, () => showPane(shownTab!, above!), { isEnabled: !isBusy && !!above });
  useCommandHandler(SelectPaneBelow, () => showPane(shownTab!, below!), { isEnabled: !isBusy && !!below });
  useCommandHandler(SelectPaneLeft, () => stepAcross(leftward), { isEnabled: canStepAcross(leftward) });
  useCommandHandler(SelectPaneRight, () => stepAcross(rightward), { isEnabled: canStepAcross(rightward) });
  // The command of each side is named by the tab that stands there.
  useCommandHandler(ShowPreviousTab, () => stepTab(leftward), { isEnabled: !isBusy && hasTabs, title: isMirrored ? NEXT_TAB : PREVIOUS_TAB });
  useCommandHandler(ShowNextTab, () => stepTab(rightward), { isEnabled: !isBusy && hasTabs, title: isMirrored ? PREVIOUS_TAB : NEXT_TAB });
  // A tab by its place. The menu has a row for each tab there is, and the first always.
  const tabCount = shownTab ? session!.tabs.length : 0;
  function useShowTab(at: number) {
    useCommandHandler(SHOW_TABS[at]!, () => {
      const into = session!.tabs[at]!;
      showPane(into, into.columns.flatMap(column => column.panes).find(pane => pane.session === into.activePane)!);
    }, { isEnabled: !isBusy && at < tabCount, isHidden: at > 0 && at >= tabCount });
  }
  useShowTab(0);
  useShowTab(1);
  useShowTab(2);
  useShowTab(3);
  useShowTab(4);
  useShowTab(5);
  useShowTab(6);
  useShowTab(7);
  useShowTab(8);
  useCommandHandler(SplitRight, () => add("right"), { isEnabled: canCreate && !!host && !!tab });
  useCommandHandler(SplitBelow, () => add("below"), { isEnabled: canCreate && !!host && !!tab });
  useCommandHandler(NewTab, () => add("tab"), { isEnabled: canCreate && !!tab });
  useCommandHandler(NewSession, () => host && start(host.id), { isEnabled: canCreate && !!host });
  useCommandHandler(Refresh, refresh, { isEnabled: !isBusy });
  // While the history is still arriving, the terminal does none of these.
  const hasScreen = !!active && (active.isLive || !!active.status);
  useCommandHandler(Copy, () => active?.terminal.copy(), { isEnabled: hasScreen && active.hasSelection });
  useCommandHandler(Paste, () => active?.terminal.paste(), { isEnabled: !!active?.isLive });
  useCommandHandler(SelectAll, () => active?.terminal.selectAll(), { isEnabled: hasScreen });
  useCommandHandler(ClearHistory, () => active?.terminal.clearHistory(), { isEnabled: hasScreen });

  function sessionTitle(item: WorkspaceSession) {
    const number = sessions.filter(other => other.environment === item.environment).indexOf(item) + 1;
    return item.title ? isolated(item.title) : t`Session ${number}`;
  }
  const hostName = host ? isolated(host.name) : t`Terminal`;
  const subtitle = session && host ? sessionTitle(session) : t`Sessions`;
  const title = session && host ? t`${hostName} · ${subtitle}` : hostName;
  const entries = environments.flatMap<MenuEntry>((environment, i) => [
    ...(i ? [{ separator: true } as const] : []),
    { group: isolated(environment.name) },
    ...sessions.filter(item => item.environment === environment.id).map(item => ({
      value: item.id, label: sessionTitle(item), isChecked: item === session, isDisabled: isBusy,
    })),
    environment.id === download?.environment && (isDownloading || isAway) ? {
      value: "download", label: isDownloading ? t`Downloading…` : t`Retry`,
    } : {
      value: `new-${environment.id}`, icon: plus, isDisabled: !canCreate,
      label: environment.id === download?.environment ? t`Retry`
        : environment.state === "stopped" ? t`Start and Open Shell` : t`New Session`,
    },
  ]);
  const chooseSession = (id: string) => {
    if (isBusy) {
      return;
    }
    const environment = environments.find(item => `new-${item.id}` === id);
    if (id === "download") {
      lookAway(false);
    } else if (environment) {
      start(environment.id);
    } else if (sessions.some(item => item.id === id)) {
      if (id !== selected) {
        setInTabs(false);
      }
      setMissing(false);
      lookAway(true);
      acknowledge();
      change({ sessions, selected: id });
    }
  };

  const notice = problem === "unavailable" ? t`Couldn’t load development environments. Try refreshing the list.`
    : problem === "developerMode" ? t`You need an administrator account. Turn on Developer Mode for your account in Settings → Account.`
    : problem === "failed" ? t`Couldn’t start a shell in this environment.`
    : problem === "uncertain" ? t`The shell may have started. Check the running sessions before starting another.`
    : problem === "uncertainUnavailable" ? t`The shell may have started. Refresh to see which sessions are running.`
    : problem === "missing" || isMissing || isGone ? t`An environment or shell is no longer available.`
    : undefined;
  if (isClosed) {
    return (
      <Reopen role="none">
        <Button testID="terminal-reopen" onPress={() => setClosed(false)}><Tr>Reopen Terminal</Tr></Button>
      </Reopen>
    );
  }

  // Widths that an older Terminal saved are drawn as they are until the window's first layout, and
  // are then kept as shares of it, which draw the same.
  const area = useRef<HostNode>(null);
  const room = useViewSize(area)?.width;
  const isInPoints = !!tab && tab.columns.some(column => column.width !== undefined);
  useLayoutEffect(() => {
    if (isInPoints && room) {
      // Columns with widths are two or more, or their shares are not kept: the insets are there.
      updateTab(fromWidths(tab, room - COLUMNS_INSET));
    }
  }, [isInPoints, room]);

  const shares = tab ? sharesOf(tab.columns) : [];
  const panes: SplitViewPane[] = tab && host ? tab.columns.map((column, i) => {
    const number = i + 1;
    // Each split pane draws its own rounded edge directly on the material.
    // SplitView reserves 10 pt for a sidebar divider, in the last column too. Each takes 2 back, which
    // keeps the visible gap at 8 pt.
    const panel = {
      id: column.id, label: t`Column ${number}`, minWidth: leastWidth(tab.columns.length), isSidebar: hasSplit,
      content: (
        <Stack role="none" $split={hasSplit}>
          {column.panes.map(pair => {
            const shell = shells.get(keyOf(pair));
            const isSelected = pair.session === tab.activePane;
            const activate = () => {
              if (!isSelected && !isBusy) {
                updateTab({ ...tab, activePane: pair.session });
              }
            };
            // CommandContextMenu asks for its items as a right press opens it. The pane that was
            // pressed is made the one in use here, before the menu takes the keyboard: after that,
            // closing it would give the keyboard, and with it the use, back to the other pane.
            const menuItems = () => {
              if (isInTabs) {
                setInTabs(false);
              }
              activate();
              return EDIT_ITEMS;
            };
            return (
              <Pane key={keyOf(pair)} role="none" $selected={hasSplit && isSelected} testID={`terminal-pane-${pair.session}`}
                onFocusWithin={hasFocus => {
                  if (hasFocus) {
                    keyboardAt.current = "shell";
                    setInTabs(false);
                    activate();
                  }
                }}>
                {shell && (
                  <CommandContextMenu label={EDIT_TITLE} items={menuItems} shouldFill testID={`terminal-menu-${pair.session}`}
                    // A block: ContextMenu takes what this returns for an effect's cleanup.
                    onOpenChange={isOpen => {
                      if (isOpen) {
                        menuPane.current = pair.session;
                      } else if (menuPane.current === pair.session) {
                        menuPane.current = undefined;
                        focusShell();
                      }
                    }}>
                    <Shell shell={shell} environment={host.name} testID={`terminal-screen-${pair.session}`}
                      textSize={12} focusRequest={focusRequest} isInactive={!isSelected} isKeyboardElsewhere={isInTabs} onRefresh={refresh} />
                  </CommandContextMenu>
                )}
              </Pane>
            );
          })}
        </Stack>
      ),
    };
    if (number === tab.columns.length) {
      return panel;
    }
    return isInPoints ? { ...panel, width: column.width ?? defaultWidth(tab.columns.length) } : { ...panel, share: shares[i] };
  }) : [];

  return (
    <>
      {sessions.flatMap(panesOf).filter(pair => open.has(keyOf(pair))).map(pair => (
        <Connection key={`${keyOf(pair)}:${attempts.get(keyOf(pair)) ?? 0}`} pair={pair} connect={service?.connect} onChange={register} />
      ))}
      <WindowFrame title={title} layout="unified" isAppWindow={!!service} width={800} height={520} testID="terminal"
        toolbar={
          <Toolbar label={title}>
            <Menu label={t`Environments and Sessions`} entries={entries} isInitiallyOpen={isInitiallyOpen}
              testID="terminal-hosts"
              trigger={
                <Row role="none" onFocusWithin={hasFocus => {
                  if (hasFocus) {
                    keyboardAt.current = "menuButton";
                  }
                }}>
                  <SessionButton label={title} description={t`Switch environments or sessions`} isDisabled={!entries.length}
                    style={{ h: metrics.height, radius: metrics.radius }}>
                    <Icon icon={server} size={14} />
                    <SessionTitle role="none">
                      <EnvironmentName testID="terminal-environment">{hostName}</EnvironmentName>
                      <SessionName>{subtitle}</SessionName>
                    </SessionTitle>
                    <Icon icon={chevronDown} size={12} />
                  </SessionButton>
                </Row>
              }
              onOpenChange={returnFromMenu}
              onAction={chooseSession} />
            {session && host && tab && (
              <>
                <Tabs
                  key={session.id}
                  label={t`Tabs`}
                  tabs={session.tabs.map((item, i) => {
                    const number = i + 1;
                    return { id: item.id, title: item.title ?? (i ? t`Shell ${number}` : t`Shell`), icon: terminal };
                  })}
                  selected={tab.id}
                  testID="terminal-tabs"
                  onSelect={(id, by) => {
                    // A press goes into the tab, the selected one too. The arrows stay in the row.
                    if (by === "press") {
                      focusShell();
                    }
                    if (id !== session.activeTab && !isBusy) {
                      setInTabs(by === "arrow");
                      update({ ...session, activeTab: id });
                    }
                  }}
                  onClose={session.tabs.length > 1 ? (id, next) => {
                    if (next) {
                      closeTab(id, next);
                    }
                  } : undefined}
                  onNew={() => add("tab")}
                />
                <JoinedButtons label={t`Split Pane`}>
                  <IconButton label={t`Split Right`} icon={columns2} isDisabled={!canCreate} testID="terminal-split-right" onPress={() => add("right")} />
                  <IconButton label={t`Split Below`} icon={rows2} isDisabled={!canCreate} testID="terminal-split-below" onPress={() => add("below")} />
                </JoinedButtons>
                <IconButton label={t`Close Pane`} icon={x} isBare
                  isDisabled={!hasSplit || isBusy} testID="terminal-close-pane"
                  onPress={closeActivePane} />
              </>
            )}
          </Toolbar>
        }
        onClose={service ? undefined : () => setClosed(true)}>
        {notice && (
          <Warning role="none">
            <Notice role="status" testID="terminal-error">{notice}</Notice>
            {tab && <Button testID="terminal-refresh" isDisabled={isBusy} onPress={refresh}><Tr>Refresh</Tr></Button>}
          </Warning>
        )}
        {tab && host ? (
          <Columns ref={area} role="none" $split={hasSplit}>
            <SplitView key={`${host.id}:${tab.id}`} panes={panes} testID="terminal-panes"
              onResize={(id, share, also) => updateTab(resized(tab, { [id]: share, ...also }))} />
          </Columns>
        ) : (
          <WindowContent isAlone>
            <SessionPicker environments={isStarting ? [] : environments} download={download} isBusy={isBusy} canCreate={canCreate} hasError={!!problem}
              hasSessions={sessions.some(item => environments.some(environment => environment.id === item.environment))} isDeveloperModeOn={isDeveloperModeOn} onRefresh={refresh} onStart={start} />
          </WindowContent>
        )}
      </WindowFrame>
    </>
  );
};

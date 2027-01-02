// T507. One OS session per pane. Grouping them into tabs and workspaces is local to Terminal.
// Keep only ids and geometry in window state, never output, folder paths or program titles.
import type { Environment, Session } from "./sessions.ts";

export interface PaneColumn {
  readonly id: string;
  readonly width?: number;
  readonly panes: readonly Session[];
}

export interface Tab {
  readonly id: string;
  readonly title?: string;
  readonly activePane: string;
  readonly columns: readonly PaneColumn[];
}

export interface WorkspaceSession {
  readonly id: string;
  readonly environment: string;
  readonly title?: string;
  readonly activeTab: string;
  readonly tabs: readonly Tab[];
}

export interface Layout {
  readonly sessions: readonly WorkspaceSession[];
  readonly selected?: string;
  /** A missing selection or lost creation reply must not select another shell on restart. */
  readonly needsChoice?: boolean;
}

export const keyOf = (pair: Session) => `${pair.environment}:${pair.session}`;
export const panesOf = (session: WorkspaceSession) => session.tabs.flatMap(tab => tab.columns.flatMap(column => column.panes));

export function newTab(pair: Session): Tab {
  const id = pair.session;
  return { id, activePane: id, columns: [{ id, panes: [pair] }] };
}

export function single(pair: Session, title?: string): WorkspaceSession {
  return { id: keyOf(pair), environment: pair.environment, title, activeTab: pair.session, tabs: [newTab(pair)] };
}

export function split(tab: Tab, pane: Session, direction: "right" | "below"): Tab {
  const columns = tab.columns.flatMap(column => {
    const at = column.panes.findIndex(item => item.session === tab.activePane);
    if (at === -1) {
      return [column];
    }
    if (direction === "right") {
      return [column, { id: pane.session, panes: [pane] }];
    }
    return [{ ...column, panes: column.panes.toSpliced(at + 1, 0, pane) }];
  });
  return { ...tab, activePane: pane.session, columns };
}

// Where the keyboard goes from pane to pane (T3158). Columns are counted from the first, which is
// at the left on a screen read from left to right. The panes of a column are all of one height.
function placeOf(tab: Tab) {
  const column = tab.columns.findIndex(item => item.panes.some(pane => pane.session === tab.activePane));
  const { panes } = tab.columns[column];
  return { column, row: panes.findIndex(pane => pane.session === tab.activePane), rows: panes.length };
}

// The one whose height holds the middle of the pane that is left; on the line between two, the upper.
function beside(column: PaneColumn, from: Tab) {
  const { row, rows } = placeOf(from);
  return column.panes[Math.ceil((2 * row + 1) * column.panes.length / (2 * rows)) - 1];
}

/** The pane above (-1) or below (1) the one in use, in its column. */
export function paneAlong(tab: Tab, by: -1 | 1): Session | undefined {
  const { column, row } = placeOf(tab);
  return tab.columns[column].panes[row + by];
}

/** The pane in the column before (-1) or after (1) that of the one in use. */
export function paneAcross(tab: Tab, by: -1 | 1): Session | undefined {
  const column = tab.columns[placeOf(tab).column + by];
  return column && beside(column, tab);
}

/** Where `into` is come to from `from`, going by -1 or 1: its column at the near edge. */
export function paneAtEdge(into: Tab, from: Tab, by: -1 | 1): Session {
  return beside(into.columns[by > 0 ? 0 : into.columns.length - 1], from);
}

// A closed pane stays available as its own session. Rebase ids on the first remaining pane
// so that opening that detached shell can never take another workspace's place.
export function keepPanes(session: WorkspaceSession, keep: (pane: Session) => boolean): WorkspaceSession | undefined {
  let activeTab: string | undefined;
  const tabs = session.tabs.flatMap(tab => {
    const columns = tab.columns.flatMap(column => {
      const panes = column.panes.filter(keep);
      return panes.length ? [{ ...column, id: panes[0].session, panes }] : [];
    });
    if (!columns.length) {
      return [];
    }
    const id = columns[0].id;
    if (tab.id === session.activeTab) {
      activeTab = id;
    }
    const hasActive = columns.some(column => column.panes.some(pane => pane.session === tab.activePane));
    return [{ ...tab, id, columns, activePane: hasActive ? tab.activePane : id }];
  });
  if (!tabs.length) {
    return undefined;
  }
  return { ...session, id: keyOf(tabs[0].columns[0].panes[0]), activeTab: activeTab ?? tabs[0].id, tabs };
}

export function serialize(layout: Layout) {
  return JSON.stringify(layout, (key, value) => key === "title" ? undefined : value);
}

// Reject partial or mixed-environment rows as a whole. A saved pair is never authority to
// connect. Reconcile it against a fresh List before letting any pane mount.
export function decode(row: string): Layout | undefined {
  try {
    const saved: Layout = JSON.parse(row);
    const seen = new Set<string>();
    const sessions = saved.sessions.map(session => {
      const { environment } = session;
      const tabs = session.tabs.map(tab => ({
        id: tab.id,
        activePane: tab.activePane,
        columns: tab.columns.map(column => ({
          id: column.id,
          width: column.width && Number.isFinite(column.width) && column.width > 0 ? column.width : undefined,
          panes: column.panes.map(pair => {
            if (pair.environment !== environment || typeof environment !== "string" ||
                typeof pair.session !== "string" || !pair.session || seen.has(keyOf(pair))) {
              throw new Error("Invalid saved pane");
            }
            seen.add(keyOf(pair));
            return { environment, session: pair.session };
          }),
        })),
      }));
      const restored = keepPanes({ id: session.id, environment, activeTab: session.activeTab, tabs }, () => true);
      if (!restored || restored.id !== session.id) {
        throw new Error("Invalid saved workspace");
      }
      return restored;
    });
    const selected = sessions.some(item => item.id === saved.selected) ? saved.selected : undefined;
    return { sessions, selected, needsChoice: saved.needsChoice === true || (!selected && sessions.length > 0) };
  } catch {
    return undefined;
  }
}

export function reconcile(saved: Layout, environments: readonly Environment[], canSelectFirst: boolean): Layout {
  const available = new Map(environments.flatMap(environment => environment.state !== "running" ? [] :
    environment.sessions.map(item => {
      const pair = { environment: environment.id, session: item.id };
      return [keyOf(pair), { pair, title: item.name }] as const;
    })));
  let selected: string | undefined;
  const sessions = saved.sessions.flatMap(session => {
    const kept = keepPanes(session, pair => available.has(keyOf(pair)));
    if (!kept) {
      return [];
    }
    if (session.id === saved.selected) {
      selected = kept.id;
    }
    const title = available.get(kept.id)?.title || undefined;
    panesOf(kept).forEach(pair => available.delete(keyOf(pair)));
    return [{ ...kept, title }];
  });
  const all = [...sessions, ...Array.from(available.values(), item => single(item.pair, item.title || undefined))];
  if (canSelectFirst && !saved.selected && !saved.needsChoice) {
    selected = all[0]?.id;
  }
  return { sessions: all, selected, needsChoice: !selected && (!!saved.selected || !!saved.needsChoice || all.length > 0) };
}

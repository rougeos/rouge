// The entry on the stage: its fake data (its fixture's database and its time) around it, and an
// error boundary, so an entry that throws shows its error and the canvas goes on. Its Quit and Close
// Window commands do nothing: the window is the canvas's.
import { Component, memo, useEffect, useMemo, useRef, type FC, type ReactNode } from "react";
import { setDb, type LiveDb } from "@rouge-kit/live-query";
import { WindowActionsContext } from "@rouge-kit/react";
import { StageContext, fixtureDbSync, fixtureKey, runNow, toDate } from "@rouge-kit/canvas";
import type { Item } from "./entries.ts";
import { ErrorView } from "./errorView.tsx";

//
// Props.
//

interface BoundaryProps {
  readonly version: number;
  readonly children: ReactNode;
  readonly onError?: (e: Error | null) => void;
}

interface EntryBodyProps {
  readonly render: () => ReactNode;
  /** A hot update draws the entry again. */
  readonly version: number;
}

interface EntryHostProps {
  readonly item: Item;
  readonly version: number;
  readonly onError?: (e: Error | null) => void;
  readonly onReady?: (isReady: boolean) => void;
}

//
// Component.
//

class Boundary extends Component<BoundaryProps, { error: Error | null }> {
  state = { error: null as Error | null };
  static getDerivedStateFromError(error: Error) {
    return { error };
  }
  componentDidCatch(error: Error) {
    this.props.onError?.(error);
  }
  componentDidUpdate(prev: { version: number }) {
    // A hot update may have fixed it: try again.
    if (prev.version !== this.props.version && this.state.error) {
      this.setState({ error: null });
      this.props.onError?.(null);
    }
  }
  render() {
    return this.state.error ? <ErrorView error={this.state.error} /> : this.props.children;
  }
}

/** The entry itself, drawn again only when it or its code changes: what the canvas changes around it,
 *  a zoom's every step among them, draws none of it anew. What the entry reads (its knobs, its
 *  contexts, its queries) renders it as ever. */
const EntryBody = memo<EntryBodyProps>(props => {
  const { render } = props;
  return <>{render()}</>;
});

const closed = new WeakSet<LiveDb>();
function closeOnce(d: LiveDb) {
  if (closed.has(d)) return;
  closed.add(d);
  try {
    d.raw.close();
  } catch (e) {
    console.error("canvas: closing a fixture's database failed:", (e as Error)?.stack ?? e);
  }
}

function useFixture(item: Item): { db: LiveDb | null; error: Error | null } {
  const fx = item.entry.db;
  const key = `${item.id}\u0000${fixtureKey(fx)}`;
  // Made in this render, the one that switches to the entry, so its first frame is its content
  // and no "preparing" frame is ever drawn (D70). A new key (the fixture's source edited) makes
  // a new database the same way; the old one is closed a moment later, once the entry's live
  // queries have let go of it.
  const made = useRef<{ key: string; db: LiveDb | null; error: Error | null } | null>(null);
  const mounted = useRef(false);
  // A database is closed once, and only when nothing shows it any more. A hot update re-runs
  // this component's effects (cleanup, then setup) while it stays mounted with the same
  // database: closing it then left the entry on a closed database, and the next switch closed it
  // a second time, which throws ("database is not open") in a timer, where nothing catches it.
  // That ended the canvas's app thread while its window stayed open (T062).
  const retire = (d: LiveDb) => setTimeout(() => {
    if (mounted.current && made.current?.db === d) return;
    closeOnce(d);
  }, 2000);
  if (fx && made.current?.key !== key) {
    const old = made.current?.db;
    try {
      made.current = { key, db: fixtureDbSync(fx), error: null };
    } catch (e) {
      console.error(`canvas: the fixture of ${item.id} failed:`, (e as Error)?.stack ?? e);
      made.current = { key, db: null, error: e as Error };
    }
    if (old) retire(old);
  }
  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      const d = made.current?.db;
      if (d) retire(d);
    };
  }, []);
  if (!fx) return { db: null, error: null };
  return { db: made.current?.db ?? null, error: made.current?.error ?? null };
}

export const EntryHost: FC<EntryHostProps> = props => {
  const { item, version, onError, onReady } = props;
  const { db, error } = useFixture(item);
  // Ready at once: a fixture is made in this render (an error is shown as the entry).
  const ready = true;
  // Live queries without an explicit database read the current one: this entry's.
  if (db) setDb(db);
  const now = item.entry.now;
  const data = useMemo(() => ({ now: runNow(toDate(now)), db }), [now instanceof Date ? now.getTime() : now, db]);
  useEffect(() => { onReady?.(ready); }, [ready, onReady]);
  if (error) return <ErrorView error={error} title="This entry's fixture failed" />;
  return (
    <StageContext.Provider value={data}>
      <WindowActionsContext.Provider value={undefined}>
        <Boundary key={item.id} version={version} onError={onError}>
          <EntryBody render={item.entry.render} version={version} />
        </Boundary>
      </WindowActionsContext.Provider>
    </StageContext.Provider>
  );
};

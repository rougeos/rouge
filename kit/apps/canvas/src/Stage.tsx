// The stage: one entry, in a frame of the chosen size, on the chosen background, at the chosen
// scale, with its fake data. An entry that throws shows its error here; the canvas goes on.
import { Component, memo, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { setDb, type LiveDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDbSync, fixtureKey, sizeOf, toDate, type Background } from "@rouge-kit/canvas";
import type { Item } from "./entries.ts";
import type { Settings } from "./state.ts";

/** The stage size an entry gets with these settings, or null for the whole stage. */
export function frameSize(item: Item, s: Pick<Settings, "size">): readonly [number, number] | null {
  return s.size === "preferred" ? sizeOf(item.entry.size) : sizeOf(s.size);
}

export function frameBackground(item: Item, s: Pick<Settings, "background">): Background {
  return s.background === "preferred" ? (item.entry.background ?? "window") : s.background;
}

// ------------------------------------------------------------------ errors

class Boundary extends Component<{ version: number; onError?: (e: Error | null) => void; children: ReactNode }, { error: Error | null }> {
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

export function ErrorView({ error, title = "This entry failed" }: { error: { message: string; stack?: string }; title?: string }) {
  // The frames that matter: the framework's own (node_modules) are left out, paths are shortened
  // to the file's name, and the message (the stack's first line) is shown once.
  const stack = (error.stack ?? "").split("\n").slice(1)
    .filter((l) => !l.includes("node_modules") && l.trim())
    .map((l) => l.replace(/(?:file:\/\/)?\/[^\s()]*\/([^/\s()]+:\d+:\d+)/g, "$1").trim())
    .slice(0, 10).join("\n");
  return (
    <view testID="canvas-error" role="alert" aria-label={error.message} className="flex flex-col self-stretch gap-2 p-3 rounded-xl bg-surface-1 border border-danger">
      <text className="text-sm font-semibold text-danger">{title}</text>
      <text className="text-xs text-primary-solid">{error.message}</text>
      {stack ? <text className="font-mono text-code-xs text-secondary-solid">{stack}</text> : null}
    </view>
  );
}

function EntryBody({ render }: { render: () => ReactNode }) {
  return <>{render()}</>;
}

// ------------------------------------------------------------------ fake data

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

export function EntryHost({ item, version, onError, onReady }: { item: Item; version: number; onError?: (e: Error | null) => void; onReady?: (ready: boolean) => void }) {
  const { db, error } = useFixture(item);
  // Ready at once: a fixture is made in this render (an error is shown as the entry).
  const ready = true;
  // Live queries without an explicit database read the current one: this entry's.
  if (db) setDb(db);
  const now = item.entry.now;
  const data = useMemo(() => ({ now: toDate(now), db }), [now instanceof Date ? now.getTime() : now, db]);
  useEffect(() => { onReady?.(ready); }, [ready, onReady]);
  if (error) return <ErrorView error={error} title="This entry's fixture failed" />;
  return (
    <StageContext.Provider value={data}>
      <Boundary key={item.id} version={version} onError={onError}>
        <EntryBody render={item.entry.render} />
      </Boundary>
    </StageContext.Provider>
  );
}

// ------------------------------------------------------------------ backgrounds

const Checker = memo(function Checker({ w, h }: { w: number; h: number }) {
  const cell = 20;
  const rows = Math.ceil(h / cell), cols = Math.ceil(w / cell);
  return (
    <view className="flex flex-col bg-surface-1" style={{ abs: [0, 0], w, h, clip: true }}>
      {Array.from({ length: rows }, (_, r) => (
        <view key={r} className="flex flex-row" style={{ h: cell }}>
          {Array.from({ length: cols }, (_, c) => (
            <view key={c} className={(r + c) % 2 ? "bg-fill-3" : undefined} style={{ w: cell, h: cell }} />
          ))}
        </view>
      ))}
    </view>
  );
});

// There is no image element yet: a composition of gradients and blurred shapes stands in for a
// photograph behind frosted surfaces.
const Backdrop = memo(function Backdrop({ w, h }: { w: number; h: number }) {
  return (
    <view className="bg-linear-to-br from-amber-200 via-rose-300 to-sky-400" style={{ abs: [0, 0], w, h, clip: true }}>
      <view className="rounded-full bg-violet-500 blur-2xl opacity-70" style={{ abs: [w * 0.08, h * 0.1], w: w * 0.35, h: w * 0.35 }} />
      <view className="rounded-full bg-emerald-400 blur-2xl opacity-70" style={{ abs: [w * 0.55, h * 0.45], w: w * 0.4, h: w * 0.3 }} />
      <view className="rounded-full bg-yellow-300 blur-xl opacity-80" style={{ abs: [w * 0.35, h * 0.05], w: w * 0.2, h: w * 0.2 }} />
      <view className="rounded-full bg-slate-900 blur-xl opacity-40" style={{ abs: [w * 0.15, h * 0.6], w: w * 0.25, h: w * 0.12 }} />
    </view>
  );
});

// ------------------------------------------------------------------ the frame

/** Size used to draw patterned backgrounds when the frame fills the stage. */
const FREE_PATTERN: [number, number] = [2000, 1400];

export function Frame({ item, settings, version, onError, onReady, testID = "canvas-frame", size: sizeOverride }: {
  item: Item; settings: Settings; version: number; testID?: string;
  onError?: (e: Error | null) => void; onReady?: (ready: boolean) => void;
  /** A size for a free entry (the stage's, when it is zoomed). */
  size?: readonly [number, number] | null;
}) {
  const size = frameSize(item, settings) ?? sizeOverride ?? null;
  const bg = frameBackground(item, settings);
  // A free entry keeps its free layout when the zoomed stage gives it a size.
  const free = !frameSize(item, settings);
  const big = !free && !!size && size[0] >= 800;
  const pad = item.entry.padding ?? (big ? 0 : 24);
  const center = item.entry.center ?? (free || item.entry.size === "popup" || settings.size === "popup");
  const [pw, ph] = size ?? FREE_PATTERN;
  const fit = (settings.size === "preferred" ? item.entry.size : settings.size) === "content";
  const body = (
    <>
      {bg === "checker" ? <Checker w={pw} h={ph} /> : null}
      {bg === "image" ? <Backdrop w={pw} h={ph} /> : null}
      <view testID="canvas-entry" className={center ? "flex flex-col grow items-center justify-center" : "flex flex-col grow"} style={{ pt: pad, pr: pad, pb: pad, pl: pad, min_h: 0 }}>
        <EntryHost key={item.id} item={item} version={version} onError={onError} onReady={onReady} />
      </view>
    </>
  );
  if (fit) {
    // `content`: the frame takes the entry's size (plus the padding), so nothing is clipped.
    const s = settings.scale;
    return (
      <view testID={testID} className="flex flex-col self-center shrink-0" style={s === 1 ? undefined : { scale: s }}>
        <view className={bg === "sunken" ? "flex flex-col bg-surface-3" : "flex flex-col bg-surface-1"} style={{ pt: pad, pr: pad, pb: pad, pl: pad }}>
          <EntryHost key={item.id} item={item} version={version} onError={onError} onReady={onReady} />
        </view>
      </view>
    );
  }
  if (!size) {
    return (
      <view testID={testID} className={bg === "sunken" ? "flex flex-col grow w-full h-full bg-surface-3" : "flex flex-col grow w-full h-full bg-surface-1"} style={{ clip: true }}>
        {body}
      </view>
    );
  }
  const [w, h] = size;
  const s = settings.scale;
  const frame = (
    <view testID={s === 1 ? testID : undefined} className={bg === "sunken" ? "flex flex-col bg-surface-3" : "flex flex-col bg-surface-1"} style={{ w, h, clip: true }}>
      {body}
    </view>
  );
  if (s === 1) return frame;
  // Scaled: the frame is drawn at its size and magnified about its centre, inside a box of the
  // magnified size, so the stage scrolls over the whole of it.
  return (
    <view testID={testID} style={{ w: w * s, h: h * s }}>
      <view style={{ abs: [(w * s - w) / 2, (h * s - h) / 2], w, h, scale: s }}>{frame}</view>
    </view>
  );
}

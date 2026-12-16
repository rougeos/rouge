// The app's data: tasks (1,000 rows) and items (10,000 rows), with live queries.
// Two backends behind one interface:
//  - "memory": in the page, plain arrays (the UI-only variant; a stand-in for SQLite).
//  - "http://...": a small Node process that holds a real SQLite file (node-side/server.mjs), one per
//    app or shared by all apps; changes arrive as server-sent events.
import { useEffect, useState } from "react";

export type Task = { id: number; title: string; notes: string; done: number };
export type Item = { id: number; label: string; value: number };
export type Filter = "all" | "open" | "done";
type Table = "tasks" | "items";

interface Backend {
  q(op: string, args?: unknown[]): Promise<any>;
  on(cb: (table: Table) => void): void;
}

function memoryBackend(): Backend {
  const tasks: Task[] = [];
  for (let i = 1; i <= 1000; i++) tasks.push({ id: i, title: `Task ${i}: write, compile, run, measure`, notes: "", done: i % 3 === 0 ? 1 : 0 });
  const items: Item[] = [];
  for (let i = 1; i <= 10000; i++) items.push({ id: i, label: `Item ${i}`, value: (i * 7919) % 1000 });
  let next = 1001;
  const subs: ((t: Table) => void)[] = [];
  const changed = (t: Table) => queueMicrotask(() => subs.forEach((s) => s(t)));
  const idx = (id: number) => tasks.findIndex((t) => t.id === id);
  const ops: Record<string, (...a: any[]) => any> = {
    tasks: (f: Filter) => (f === "all" ? tasks.slice() : tasks.filter((t) => (f === "done" ? t.done : !t.done))),
    openCount: () => tasks.filter((t) => !t.done).length,
    items: () => items.slice(),
    addTask: (title: string) => { tasks.push({ id: next++, title, notes: "", done: 0 }); changed("tasks"); },
    toggleTask: (id: number) => { const i = idx(id); tasks[i] = { ...tasks[i], done: tasks[i].done ? 0 : 1 }; changed("tasks"); },
    saveTask: (id: number, title: string, notes: string) => { const i = idx(id); tasks[i] = { ...tasks[i], title, notes }; changed("tasks"); },
    renameTask: (id: number, title: string) => { const i = idx(id); tasks[i] = { ...tasks[i], title }; changed("tasks"); },
    deleteTask: (id: number) => { tasks.splice(idx(id), 1); changed("tasks"); },
    bumpItem: (id: number) => { const it = items[id - 1]; items[id - 1] = { ...it, value: it.value + 1 }; changed("items"); },
  };
  return { q: async (op, args = []) => ops[op](...args), on: (cb) => subs.push(cb) };
}

function httpBackend(base: string, app: string): Backend {
  const subs: ((t: Table) => void)[] = [];
  const es = new EventSource(`${base}/events?app=${encodeURIComponent(app)}`);
  es.onmessage = (e) => subs.forEach((s) => s(e.data as Table));
  return {
    q: async (op, args = []) => {
      const r = await fetch(`${base}/q`, { method: "POST", body: JSON.stringify({ app, op, args }) });
      return r.json();
    },
    on: (cb) => subs.push(cb),
  };
}

const params = new URLSearchParams(location.search);
const where = params.get("backend") ?? "memory";
export const backend: Backend = where === "memory" ? memoryBackend() : httpBackend(where, params.get("app") ?? "demo");

const listeners = new Map<Table, Set<() => void>>();
backend.on((t) => listeners.get(t)?.forEach((l) => l()));

// Keeps unchanged rows as the same objects, so memo'd rows do not re-render.
function reconcile<T extends { id: number }>(prev: T[] | undefined, next: T[]): T[] {
  if (!prev || !Array.isArray(next)) return next;
  const old = new Map(prev.map((r) => [r.id, r]));
  return next.map((r) => {
    const o = old.get(r.id);
    if (!o) return r;
    for (const k in r) if ((r as any)[k] !== (o as any)[k]) return r;
    return o;
  });
}

/** A live query: re-runs when its table changes. */
export function useLive<T>(table: Table, op: string, args: unknown[], init: T): T {
  const [v, setV] = useState<T>(init);
  const key = JSON.stringify(args);
  useEffect(() => {
    let alive = true;
    const run = () => backend.q(op, args).then((r) => alive && setV((p: any) => (Array.isArray(r) ? (reconcile(p, r) as any) : r)));
    run();
    let set = listeners.get(table);
    if (!set) listeners.set(table, (set = new Set()));
    set.add(run);
    return () => { alive = false; set!.delete(run); };
  }, [table, op, key]);
  return v;
}

export const addTask = (title: string) => backend.q("addTask", [title]);
export const toggleTask = (t: Task) => backend.q("toggleTask", [t.id]);
export const saveTask = (id: number, title: string, notes: string) => backend.q("saveTask", [id, title, notes]);
export const renameTask = (id: number, title: string) => backend.q("renameTask", [id, title]);
export const deleteTask = (id: number) => backend.q("deleteTask", [id]);
export const bumpItem = (id: number) => backend.q("bumpItem", [id]);

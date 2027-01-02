// Terminal's client for com.rougeos.Environments.varlink (T507). Creating a shell is a
// separate, one-shot action. Only the returned pair is needed to open or restore a window.
// What changes elsewhere is followed through Kit's list (T3128).
import type { TerminalHandle, TerminalInputHandler, TerminalSize, TerminalViewProps } from "@rouge-kit/components";
import {
  callService,
  openServiceStream,
  type ServiceMethod,
  type ServiceResult,
  type ServiceStream,
  type StreamWrite,
  current,
  watch,
} from "@rouge-kit/system";
import { developmentEnvironments } from "@rouge-kit/system/environments";
import { detachFrame, inputFrames, resizeFrame, sessionReader, type SessionEvent } from "./sessionFrames.ts";

const service = {
  interface: "com.rougeos.Environments",
  socket: { perPerson: "rouge-environments/sessions.sock" },
};

export interface Session {
  readonly environment: string;
  readonly session: string;
}

interface Ended {
  readonly id: string;
  readonly name: string;
  readonly cause: string;
}

export interface Environment {
  readonly id: string;
  readonly name: string;
  readonly state: "running" | "stopped";
  /** The image is not on this computer yet. Left out once it is, and by a service that doesn't say. */
  readonly needsDownload?: boolean;
  readonly folders: readonly string[];
  readonly sessions: readonly {
    readonly id: string;
    readonly name: string;
    readonly windows: number;
    readonly folder?: string;
  }[];
  /** Sessions there may be: their holders did not answer in time. None of them is in `sessions`.
   *  Left out where there is none, and by a service from before it said (T3216). */
  readonly unanswered?: readonly string[];
  readonly ended: readonly Ended[];
}

function record(value: unknown): Record<string, unknown> {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new Error("Expected an object");
  return value as Record<string, unknown>;
}

function items(value: unknown): unknown[] {
  if (!Array.isArray(value)) throw new Error("Expected a list");
  return value;
}

function text(value: unknown): string {
  if (typeof value !== "string") throw new Error("Expected a string");
  return value;
}

function id(value: unknown) {
  const key = text(value);
  if (!key) throw new Error("Missing id");
  return key;
}

/** What a List answers with, and whether the person has Developer Mode on. Left out where that is not
 *  known, which is not "off". */
export type Listing = ServiceResult<readonly Environment[]> & { readonly isDeveloperModeOn?: boolean };

const list: ServiceMethod<Record<string, never>, {
  readonly environments: readonly Environment[];
  readonly isDeveloperModeOn?: boolean;
}> = {
  service,
  method: "List",
  read: reply => {
    const { environments, dev_mode } = record(reply);
    if (dev_mode != null && typeof dev_mode !== "boolean") throw new Error("Invalid Developer Mode");
    const read = items(environments).map((item): Environment => {
      const environment = record(item);
      const { state } = environment;
      if (state !== "running" && state !== "stopped") throw new Error("Unknown environment state");
      const environmentId = id(environment.id);
      const setup = environment.setup == null ? undefined : text(record(environment.setup).state);
      const unanswered = environment.unanswered == null ? [] : items(environment.unanswered).map(row => {
        const entry = record(row);
        if (entry.environment !== environmentId) throw new Error("Invalid session");
        return id(entry.id);
      });
      return {
        id: environmentId,
        name: text(environment.name),
        state,
        ...(setup && setup !== "ready" && { needsDownload: true }),
        folders: items(environment.folders).map(text),
        sessions: items(environment.sessions).map(row => {
          const { environment, id: key, name, windows, folder } = record(row);
          if (environment !== environmentId || typeof windows !== "number" || !Number.isSafeInteger(windows) || windows < 0) {
            throw new Error("Invalid session");
          }
          return { id: id(key), name: text(name), windows, folder: folder == null ? undefined : text(folder) };
        }),
        ...(unanswered.length && { unanswered }),
        ended: items(environment.ended).map(row => {
          const entry = record(row);
          return { id: id(entry.id), name: text(entry.name), cause: text(entry.cause) };
        }),
      };
    });
    return { environments: read, ...(typeof dev_mode === "boolean" && { isDeveloperModeOn: dev_mode }) };
  },
};

export async function listEnvironments(signal?: AbortSignal): Promise<Listing> {
  const result = await callService(list, {}, { signal });
  if (result.kind !== "done") return result;
  const { environments, isDeveloperModeOn } = result.value;
  return { kind: "done", value: environments, ...(isDeveloperModeOn !== undefined && { isDeveloperModeOn }) };
}

/** What the service says by itself after a change. */
export type News = Pick<Listing, "isDeveloperModeOn"> & {
  readonly environments: readonly Pick<Environment, "id" | "name" | "state" | "folders" | "needsDownload">[];
};

/** Tells each reading of the environments that Kit's list makes: at each change, which in the sandbox
 * the service says (`Watch`), and once as it begins. A reading that failed or was refused is not told.
 * Returns the end of it. */
export function followEnvironments(onNews: (news: News) => void): () => void {
  const { list } = developmentEnvironments;
  return watch(list, () => {
    const now = current(list);
    if (now.kind !== "value" || now.value.kind !== "read") return;
    const { environments, isDeveloperModeOn } = now.value;
    onNews({
      ...(isDeveloperModeOn !== undefined && { isDeveloperModeOn }),
      environments: environments.map(({ id, name, state, folders, setup }) => (
        { id, name, state, folders, ...(setup.kind !== "ready" && { needsDownload: true }) }
      )),
    });
  });
}

const create: ServiceMethod<TerminalSize & { readonly environment: string; readonly name?: string }, string> = {
  service,
  method: "NewSession",
  // Starting an environment and its holder may outlast a normal call.
  timeoutMs: Infinity,
  read: reply => id(record(reply).session),
};

type Failure = Exclude<ServiceResult<never>, { kind: "done" }>;

function isUncertain(result: Failure) {
  return result.kind === "unknown" || (result.kind === "failed" && result.error === service.interface + ".NotKnown");
}

type Creation = ServiceResult<Session> | {
  readonly kind: "uncertain";
  readonly failure: Failure;
  readonly refreshed: ServiceResult<readonly Environment[]>;
};

/** A lost answer or NotKnown can leave a detached shell. Show the list for a person to
 * choose from. Never guess which one was created, even if there's only one. */
export async function newSession(environment: string, size: TerminalSize, signal: AbortSignal, name?: string): Promise<Creation> {
  const { rows, columns } = size;
  const result = await callService(create, { environment, rows, columns, name }, { signal });
  if (result.kind === "done") return { kind: "done", value: { environment, session: result.value } };
  if (isUncertain(result)) {
    return { kind: "uncertain", failure: result, refreshed: await listEnvironments(signal) };
  }
  return result;
}

const attach: ServiceMethod<Session & TerminalSize & { readonly sizes: true }, undefined> = {
  service,
  method: "Attach",
  read: () => undefined,
};

type End = Extract<SessionEvent, { kind: "ended" | "disconnected" }> | { readonly kind: "detached" };
export interface Attachment {
  /** Await each operation. A concurrent write returns full without taking any input.
   * An over result can follow a partial paste. Never send the paste again automatically. */
  readonly input: (bytes: Uint8Array) => Promise<StreamWrite>;
  readonly resize: (rows: number, columns: number) => Promise<StreamWrite>;
  readonly detach: () => Promise<void>;
}

export interface SessionWindow {
  readonly signal: AbortSignal;
  readonly size: (attempt: number) => TerminalSize | Promise<TerminalSize | undefined>;
  /** Reset the control for each new replay. Writes stay disabled until replayed. */
  readonly onAttach: (attachment: Attachment) => void;
  /** Return the control’s write promise to hold back even the next frame in this read. */
  readonly onEvent: (event: Exclude<SessionEvent, { kind: "ended" }>) => void | Promise<void>;
  readonly onRefresh: (environments: readonly Environment[]) => void;
}

async function follow(stream: ServiceStream, window: SessionWindow): Promise<End> {
  let end: End | undefined;
  let detaching: Promise<StreamWrite> | undefined;
  let isLive = false;
  let isWriting = false;
  let release: (() => void) | undefined;
  const reader = sessionReader(event => {
    if (end || window.signal.aborted) return;
    if (event.kind === "ended" || event.kind === "disconnected") end = event;
    if (event.kind === "replayed") isLive = true;
    if (event.kind === "ended") return;
    const pending = window.onEvent(event);
    if (!pending || typeof pending.then !== "function") return;
    // Keep only the current waiter. Racing each frame against a shared cancellation
    // promise would retain a reaction per frame until the window closes.
    return new Promise<void>((resolve, reject) => {
      pending.then(resolve, reject);
      if (window.signal.aborted || end?.kind === "detached") resolve();
      else release = resolve;
    }).finally(() => { release = undefined; });
  });

  function stopReading() {
    reader.close();
    release?.();
  }

  async function write(frames: Iterable<Uint8Array>): Promise<StreamWrite> {
    if (end || window.signal.aborted) return "over";
    if (!isLive || isWriting) return "full";
    isWriting = true;
    try {
      for (const frame of frames) {
        if (end || window.signal.aborted) return "over";
        const result = await stream.write(frame);
        // Even after a failed write, keep reading through the last buffered status.
        if (result !== "written") return result;
      }
      return "written";
    } finally {
      isWriting = false;
    }
  }

  window.signal.addEventListener("abort", stopReading);
  try {
    window.onAttach({
      input: bytes => write(inputFrames(bytes)),
      resize: (rows, columns) => write([resizeFrame(rows, columns)]),
      detach: async () => {
        // A pending disconnect notification can still be cancelled before reconnect.
        if (end?.kind === "disconnected") {
          end = { kind: "detached" };
          stopReading();
          return;
        }
        if (end) return;
        end = { kind: "detached" };
        stopReading();
        detaching = stream.write(detachFrame());
        await detaching;
        stream.close();
      },
    });
    while (!end && !window.signal.aborted) {
      const read = await stream.read();
      if (read.kind === "bytes") await reader.push(read.bytes);
      else await reader.disconnect();
    }
    // detach may have been requested synchronously inside onAttach or onEvent.
    if (detaching) await detaching;
    return end ?? { kind: "detached" };
  } finally {
    end ??= { kind: "detached" };
    window.signal.removeEventListener("abort", stopReading);
    stopReading();
    stream.close();
  }
}

/** Reconcile after every broken stream. Try once automatically so a broken holder
 * cannot cause a tight loop. A missing session alone does not establish an exit. */
export async function attachSession(
  pair: Session, window: SessionWindow,
): Promise<End | Failure | { readonly kind: "recorded"; readonly ended: Ended } | { readonly kind: "missingEnvironment" }> {
  const { environment, session } = pair;
  const { signal } = window;
  for (let attempt = 0; !signal.aborted; attempt++) {
    const size = await window.size(attempt);
    if (!size || signal.aborted) {
      break;
    }
    const { rows, columns } = size;
    const result = await openServiceStream(attach, { environment, session, rows, columns, sizes: true }, { signal });
    if (signal.aborted) {
      if (result.kind === "open") result.stream.close();
      break;
    }
    // The holder can accept this window just before the reply is lost.
    // Check the pair in that case as well as after a broken stream.
    const end = result.kind === "open" ? await follow(result.stream, window) : result;
    if (signal.aborted || end.kind === "ended" || end.kind === "detached") return end;
    if (end.kind !== "disconnected" && !isUncertain(end)) return end;
    const refreshed = await listEnvironments(signal);
    if (signal.aborted) break;
    if (refreshed.kind !== "done") return refreshed;
    window.onRefresh(refreshed.value);
    const selected = refreshed.value.find(entry => entry.id === environment);
    if (!selected) return { kind: "missingEnvironment" };
    const ended = selected.ended.find(entry => entry.id === session);
    if (ended) return { kind: "recorded", ended };
    if (attempt || selected.state !== "running" || !selected.sessions.some(entry => entry.id === session)) return end;
  }
  return { kind: "detached" };
}

export interface TerminalConnection extends Pick<TerminalViewProps, "onResize"> {
  readonly finished: ReturnType<typeof attachSession>;
  readonly onInput: TerminalInputHandler;
  readonly detach: () => Promise<void>;
}

/** One handle and its listeners belong to one pair. On a broken stream, replay
 * into the same handle. On a change of pair, detach and mount a fresh view. */
export function connectTerminal(
  pair: Session, terminal: TerminalHandle, initialSize: TerminalSize, signal: AbortSignal, onRefresh: SessionWindow["onRefresh"],
  onLive?: (isLive: boolean) => void,
): TerminalConnection {
  const stop = new AbortController();
  const lifetime = AbortSignal.any([signal, stop.signal]);
  let current: Attachment | undefined;
  let live: Attachment | undefined;

  const finished = attachSession(pair, {
    signal: lifetime,
    // The pane may have changed while replaying or disconnected. The last
    // size from the session could even be that of another window.
    size: attempt => attempt === 0 ? initialSize : terminal.measured(lifetime),
    onRefresh,
    onAttach(attachment) {
      current = attachment;
      terminal.reset();
    },
    onEvent(event) {
      switch (event.kind) {
        case "size":
          return terminal.setSize({ columns: event.columns, rows: event.rows });
        case "output":
          return terminal.write(event.bytes);
        case "replayed":
          live = current;
          onLive?.(true);
          return terminal.goLive();
        case "disconnected":
          live = current = undefined;
          onLive?.(false);
      }
    },
  }).finally(() => {
    live = current = undefined;
  });

  return {
    finished,
    onInput: async bytes => live ? live.input(bytes) : "over",
    onResize: async next => live ? live.resize(next.rows, next.columns) : "over",
    async detach() {
      live = undefined;
      if (current) {
        await current.detach();
      } else {
        // Still opening, or reconciling a loss. Do not attach after closing.
        stop.abort();
      }
      await finished;
    },
  };
}

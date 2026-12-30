// Terminal's client for com.rougeos.Environments.varlink (T507). Creating a shell is a
// separate, one-shot action. Only the returned pair is needed to open or restore a window.
import {
  callService,
  openServiceStream,
  type ServiceMethod,
  type ServiceResult,
  type ServiceStream,
  type StreamWrite,
} from "@rouge-kit/system";
import { detachFrame, inputFrames, resizeFrame, sessionReader, type SessionEvent } from "./sessionFrames.ts";

const service = {
  interface: "com.rougeos.Environments",
  socket: { perPerson: "rouge-environments/sessions.sock" },
};

interface Size {
  readonly rows: number;
  readonly columns: number;
}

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
  readonly folders: readonly string[];
  readonly sessions: readonly {
    readonly id: string;
    readonly name: string;
    readonly windows: number;
    readonly folder?: string;
  }[];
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

const list: ServiceMethod<Record<string, never>, readonly Environment[]> = {
  service,
  method: "List",
  read: reply => items(record(reply).environments).map(item => {
    const environment = record(item);
    const { state } = environment;
    if (state !== "running" && state !== "stopped") throw new Error("Unknown environment state");
    const environmentId = id(environment.id);
    return {
      id: environmentId,
      name: text(environment.name),
      state,
      folders: items(environment.folders).map(text),
      sessions: items(environment.sessions).map(row => {
        const { environment, id: key, name, windows, folder } = record(row);
        if (environment !== environmentId || typeof windows !== "number" || !Number.isSafeInteger(windows) || windows < 0) {
          throw new Error("Invalid session");
        }
        return { id: id(key), name: text(name), windows, folder: folder == null ? undefined : text(folder) };
      }),
      ended: items(environment.ended).map(row => {
        const entry = record(row);
        return { id: id(entry.id), name: text(entry.name), cause: text(entry.cause) };
      }),
    };
  }),
};

export function listEnvironments(signal?: AbortSignal) {
  return callService(list, {}, { signal });
}

const create: ServiceMethod<Size & { readonly environment: string; readonly name?: string }, string> = {
  service,
  method: "NewSession",
  // Starting an environment and its holder may outlast a normal call.
  timeoutMs: Infinity,
  read: reply => id(record(reply).session),
};

type Failure = Exclude<ServiceResult<never>, { kind: "done" }>;
type Creation = ServiceResult<Session> | {
  readonly kind: "uncertain";
  readonly failure: Failure;
  readonly refreshed: ServiceResult<readonly Environment[]>;
};

/** A lost answer or NotKnown can leave a detached shell. Show the list for a person to
 * choose from. Never guess which one was created, even if there's only one. */
export async function newSession(environment: string, size: Size, signal: AbortSignal, name?: string): Promise<Creation> {
  const { rows, columns } = size;
  const result = await callService(create, { environment, rows, columns, name }, { signal });
  if (result.kind === "done") return { kind: "done", value: { environment, session: result.value } };
  if (result.kind === "unknown" || (result.kind === "failed" && result.error === service.interface + ".NotKnown")) {
    return { kind: "uncertain", failure: result, refreshed: await listEnvironments(signal) };
  }
  return result;
}

const attach: ServiceMethod<Session & Size, undefined> = {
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
  readonly size: () => Size;
  /** Reset the control for each new replay. Writes stay disabled until replayed. */
  readonly onAttach: (attachment: Attachment) => void;
  readonly onEvent: (event: Exclude<SessionEvent, { kind: "ended" }>) => void;
  readonly onRefresh: (environments: readonly Environment[]) => void;
}

async function follow(stream: ServiceStream, window: SessionWindow): Promise<End> {
  let end: End | undefined;
  let detaching: Promise<StreamWrite> | undefined;
  let isLive = false;
  let isWriting = false;
  const reader = sessionReader(event => {
    if (end || window.signal.aborted) return;
    if (event.kind === "ended" || event.kind === "disconnected") end = event;
    if (event.kind === "replayed") isLive = true;
    if (event.kind !== "ended") window.onEvent(event);
  });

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

  try {
    window.onAttach({
      input: bytes => write(inputFrames(bytes)),
      resize: (rows, columns) => write([resizeFrame(rows, columns)]),
      detach: async () => {
        if (end) return;
        end = { kind: "detached" };
        detaching = stream.write(detachFrame());
        await detaching;
        stream.close();
      },
    });
    while (!end && !window.signal.aborted) {
      const read = await stream.read();
      if (read.kind === "bytes") reader.push(read.bytes);
      else reader.disconnect();
    }
    // detach may have been requested synchronously inside onAttach or onEvent.
    if (detaching) await detaching;
    return end ?? { kind: "detached" };
  } finally {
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
    const { rows, columns } = window.size();
    const result = await openServiceStream(attach, { environment, session, rows, columns }, { signal });
    if (signal.aborted) {
      if (result.kind === "open") result.stream.close();
      break;
    }
    if (result.kind !== "open") return result;
    const end = await follow(result.stream, window);
    if (end.kind !== "disconnected" || signal.aborted) return end;
    const refreshed = await listEnvironments(signal);
    if (signal.aborted) break;
    if (refreshed.kind !== "done") return refreshed;
    window.onRefresh(refreshed.value);
    const selected = refreshed.value.find(entry => entry.id === environment);
    if (!selected) return { kind: "missingEnvironment" };
    const ended = selected.ended.find(entry => entry.id === session);
    if (ended) return { kind: "recorded", ended };
    if (attempt || !selected.sessions.some(entry => entry.id === session)) return end;
  }
  return { kind: "detached" };
}

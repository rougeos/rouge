// Calls to the system's own services over their sockets (T817, D237): one typed call for a request
// with one answer (callService), one for a request that says how far it is (followService). It is
// a client for our services, whose pages are in os/docs, and never a general binding to the bus.
//
// The messages are Varlink's: one JSON object and a zero byte each way, one call a connection.
// A call with `more` is answered several times, each answer but the last marked `continues`.
//
// What a result says first is whether the service may have acted. `notSent`: nothing happened.
// `unknown`: the call went out and its end was not seen, so whoever asked decides what to do; it
// is never sent again from here. Closing the connection stops the answers, not the work.
//
// A service may refuse a caller and close before it has taken the call. The write then fails, and
// the answer lies in the socket, where it is read.
//
// Node's connect does not wait: a service whose queue is full refuses it (EAGAIN), so it is tried
// again for a moment. Node's socket module is taken at the first call.
import type { Socket } from "node:net";

/** Where a service listens, as its page says. */
export type ServiceSocket =
  /** One that runs for each person: its place in the person's runtime folder. */
  | { readonly perPerson: string }
  /** One of the whole machine: its whole path. */
  | { readonly path: string };

export interface ServiceAddress {
  /** The interface's name, which its methods and its errors start with. */
  readonly interface: string;
  /** The name it had before, while a service may still know only that one. It is asked by this name
   *  when it does not know the other, and has done nothing. */
  readonly formerInterface?: string;
  readonly socket: ServiceSocket;
}

/** One method of a service, taking `P` and answering `R`. */
export interface ServiceMethod<P extends object, R> {
  readonly service: ServiceAddress;
  /** Its name, without the interface's. */
  readonly method: string;
  /** The answer's parameters as `R`. It throws at what is not one, and passes over a field it
   *  does not know: a service may say more than it used to. */
  readonly read: (parameters: unknown) => R;
  /** The longest wait: for the answer (10 s), or, when followed, for each next one (30 s). */
  readonly timeoutMs?: number;
  /** It answers each time something changes, which may be never: followed, only its first answer is
   *  waited for. A source reads it (serviceSource.ts). */
  readonly isSubscription?: boolean;
  /** The longest answer taken: 1 MiB. */
  readonly maxBytes?: number;
}

/** How a call ended. */
export type ServiceResult<R> =
  | { readonly kind: "done"; readonly value: R }
  /** The service's own error: its whole name, and its parameters as they came. */
  | { readonly kind: "failed"; readonly error: string; readonly parameters: Readonly<Record<string, unknown>> }
  | { readonly kind: "notSent"; readonly reason: NotSentReason }
  | { readonly kind: "unknown"; readonly reason: UnknownReason };

/** Nothing reached the service. `noService`: there is none here, or this app cannot see it, as in a
 *  sandbox. `notAllowed`: the system does not let this app open the socket. `busy`: its queue
 *  stayed full. `tooLong`: the call is longer than a service takes. `noConnection`: the socket could
 *  not be used, or the service closed it before it had taken the call, and said nothing. */
export type NotSentReason = "noService" | "notAllowed" | "busy" | "tooLong" | "noConnection" | "stopped";

/** The call was sent, and its end was not seen. `closed`: the service ended, was full, or would not
 *  say why. `unreadable`: what came is not an answer this app knows. */
export type UnknownReason = "closed" | "timeout" | "unreadable" | "tooLarge" | "stopped";

export interface CallOptions {
  /** Ends the wait when aborted: nothing is delivered after. */
  readonly signal?: AbortSignal;
}

export interface FollowOptions<R> extends CallOptions {
  /** Each answer before the last. */
  readonly onProgress: (value: R) => void;
}

/** The longest call a service of ours takes, without its zero byte (os/docs/service.md). */
const MAX_CALL_BYTES = 4096;
const MAX_ANSWER_BYTES = 1 << 20;
const CALL_MS = 10_000;
const SILENCE_MS = 30_000;
/** How long a full queue is tried, and how often. */
const FULL_MS = 1000;
const FULL_PAUSE_MS = 50;

/** Asks once and waits for the one answer. It rejects never. */
export function callService<P extends object, R>(method: ServiceMethod<P, R>, parameters: P, options: CallOptions = {}): Promise<ServiceResult<R>> {
  return ask(method, parameters, options.signal, undefined);
}

/** Asks once, and gives each answer before the last to `onProgress`. It rejects only with what
 *  `onProgress` throws. */
export function followService<P extends object, R>(method: ServiceMethod<P, R>, parameters: P, options: FollowOptions<R>): Promise<ServiceResult<R>> {
  return ask(method, parameters, options.signal, options.onProgress);
}

function socketPath(socket: ServiceSocket): string | undefined {
  if ("path" in socket) return socket.path;
  const folder = process.env.XDG_RUNTIME_DIR;
  return folder ? `${folder}/${socket.perPerson}` : undefined;
}

function notSentReason(code: string | undefined): NotSentReason {
  switch (code) {
    case "ENOENT": case "ENOTDIR": case "ECONNREFUSED": return "noService";
    case "EACCES": case "EPERM": return "notAllowed";
    case "EAGAIN": return "busy";
    default: return "noConnection";
  }
}

function isRecord(v: unknown): v is Record<string, unknown> {
  return typeof v === "object" && v !== null && !Array.isArray(v);
}

/** What a service answers to a name it does not know. Ours say `MethodNotFound` for both. */
const NOT_KNOWN_THERE: readonly string[] = ["org.varlink.service.InterfaceNotFound", "org.varlink.service.MethodNotFound"];

async function ask<P extends object, R>(
  method: ServiceMethod<P, R>, parameters: P, signal: AbortSignal | undefined, onProgress: ((value: R) => void) | undefined,
): Promise<ServiceResult<R>> {
  const result = await exchange(method, parameters, signal, onProgress);
  const { formerInterface, ...service } = method.service;
  if (!formerInterface || result.kind !== "failed" || !NOT_KNOWN_THERE.includes(result.error)) return result;
  return exchange({ ...method, service: { ...service, interface: formerInterface } }, parameters, signal, onProgress);
}

function exchange<P extends object, R>(
  method: ServiceMethod<P, R>, parameters: P, signal: AbortSignal | undefined, onProgress: ((value: R) => void) | undefined,
): Promise<ServiceResult<R>> {
  const { service, read, maxBytes = MAX_ANSWER_BYTES } = method;
  const timeoutMs = method.timeoutMs ?? (onProgress ? SILENCE_MS : CALL_MS);
  const path = socketPath(service.socket);
  const call = Buffer.from(JSON.stringify({ method: `${service.interface}.${method.method}`, parameters, ...(onProgress && { more: true }) }) + "\0");
  if (call.length - 1 > MAX_CALL_BYTES) return Promise.resolve({ kind: "notSent", reason: "tooLong" });
  if (signal?.aborted) return Promise.resolve({ kind: "notSent", reason: "stopped" });
  if (path === undefined) return Promise.resolve({ kind: "notSent", reason: "noService" });

  const { createConnection } = process.getBuiltinModule("node:net");
  return new Promise((resolve, reject) => {
    const started = performance.now();
    let socket: Socket | undefined;
    let retry: ReturnType<typeof setTimeout> | undefined;
    let isSent = false;
    /** The write failed, so the service never had the call: it ends with its zero byte. */
    let isUntaken = false;
    let isOver = false;

    const end = (settle: () => void) => {
      if (isOver) return;
      isOver = true;
      clearTimeout(wait);
      clearTimeout(retry);
      signal?.removeEventListener("abort", stop);
      socket?.destroy();
      settle();
    };
    const finish = (result: ServiceResult<R>) => end(() => resolve(result));
    // Without an answer, a call that was never taken is not one that may have been acted on.
    const lose = (reason: UnknownReason) => finish(isUntaken ? { kind: "notSent", reason: "noConnection" } : { kind: "unknown", reason });
    const stop = () => (isSent ? lose("stopped") : finish({ kind: "notSent", reason: "stopped" }));
    const wait = setTimeout(() => (isSent ? lose("timeout") : finish({ kind: "notSent", reason: "busy" })), timeoutMs);
    signal?.addEventListener("abort", stop);

    const take = (message: Buffer) => {
      let value: R;
      let isLast: boolean;
      try {
        const answer: unknown = JSON.parse(message.toString("utf8"));
        if (!isRecord(answer)) return lose("unreadable");
        const given = answer.parameters ?? {};
        if (typeof answer.error === "string") {
          return finish({ kind: "failed", error: answer.error, parameters: isRecord(given) ? given : {} });
        }
        isLast = answer.continues !== true;
        if (!isLast && !onProgress) return lose("unreadable");
        value = read(given);
      } catch {
        return lose("unreadable");
      }
      if (isLast) return finish({ kind: "done", value });
      if (method.isSubscription) clearTimeout(wait);
      else wait.refresh();
      try {
        onProgress?.(value);
      } catch (error) {
        end(() => reject(error));
      }
    };

    // The pieces of an answer that has not ended yet, joined once it has.
    let pieces: Buffer[] = [];
    let length = 0;
    const onData = (data: Buffer) => {
      let rest = data;
      while (!isOver) {
        const zero = rest.indexOf(0);
        const piece = zero < 0 ? rest : rest.subarray(0, zero);
        length += piece.length;
        if (length > maxBytes) return lose("tooLarge");
        pieces.push(piece);
        if (zero < 0) return;
        const message = Buffer.concat(pieces);
        pieces = [];
        length = 0;
        rest = rest.subarray(zero + 1);
        take(message);
        if (rest.length === 0) return;
      }
    };

    // Node destroys the socket at a failed write, before it has read a byte of it, and until then
    // only its descriptor can be read: which Node does not offer, so this takes it from inside.
    // Where that fails, there is no answer.
    const readWhatLies = (s: Socket) => {
      isUntaken = true;
      try {
        const { readSync } = process.getBuiltinModule("node:fs");
        const fd = (s as Socket & { readonly _handle?: { readonly fd?: number } })._handle?.fd;
        const buffer = Buffer.alloc(65536);
        let taken = 0;
        for (let n = 0; fd !== undefined && !isOver && taken <= maxBytes && (n = readSync(fd, buffer)) > 0; taken += n) {
          onData(Buffer.from(buffer.subarray(0, n)));
        }
      } catch {
        // Nothing more lies there.
      }
      lose("closed");
    };

    const connect = () => {
      const s = createConnection(path);
      socket = s;
      s.on("connect", () => {
        isSent = true;
        s.write(call, (error) => {
          if (error && !isOver) readWhatLies(s);
        });
      });
      s.on("data", onData);
      s.on("error", (error: NodeJS.ErrnoException) => {
        if (isSent) return lose("closed");
        if (error.code === "EAGAIN" && !isOver && performance.now() - started < FULL_MS) {
          retry = setTimeout(connect, FULL_PAUSE_MS);
          return;
        }
        finish({ kind: "notSent", reason: notSentReason(error.code) });
      });
      s.on("close", () => {
        if (isSent) lose("closed");
      });
    };
    connect();
  });
}

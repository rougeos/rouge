// Calls to the system's own services over their sockets (T817, D237): one typed call for a request
// with one answer (callService), one for a request that says how far it is (followService). It is
// a client for our services, whose pages are in os/docs, and never a general binding to the bus.
//
// The messages are Varlink's: one JSON object and a zero byte each way, one call a connection.
// A call with `more` is answered several times, each answer but the last marked `continues`. A call
// with `upgrade` is answered once, and the connection is then a stream of bytes (serviceStream.ts).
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
//
// A call that takes a password (`passwords`) is written and sent by the framework's native part, which
// alone has the text (D248). It gives the connection, and from there on all is the same.
import type { Socket } from "node:net";
import type { PasswordCalls } from "@rouge-kit/react/password-call";
import type { PeerCheck } from "@rouge-kit/react/socket-peer";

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
  /** Who has to hold the other end, for a call that says what no other program may hear, or whose
   *  answer is acted on: `desktopPeer`, of `@rouge-kit/react/socket-peer`. Asked of each connection
   *  before a byte is written; where it says no, nothing is sent: `notAllowed`. Not with `passwords`. */
  readonly peer?: PeerCheck;
}

/** One method of a service, taking `P` and answering `R`. */
export interface ServiceMethod<P extends object, R> {
  readonly service: ServiceAddress;
  /** Its name, without the interface's. */
  readonly method: string;
  /** The answer's parameters as `R`. It throws at what is not one, and passes over a field it
   *  does not know: a service may say more than it used to. */
  readonly read: (parameters: unknown) => R;
  /** The longest wait: for the answer (10 s), or, when followed, for each next one (30 s). `Infinity`:
   *  no limit, for a call that its service may work on for as long as it takes. */
  readonly timeoutMs?: number;
  /** Some of its parameters are passwords, each given as the `Password` of its field: `passwordCalls`, of
   *  `@rouge-kit/react/password-call`, which sends it. It is on the native part's list of such calls
   *  (crates/core/src/password_calls.rs), which says where it goes. With `callService` only.
   *
   *  It goes out once or not at all: what the fields hold a moment later is not what the person confirmed. It
   *  has no time limit. Once it is done the fields it took are emptied, and so they are where its wait was
   *  given up while it was going out. A service that closes without an answer is `closed` here, whether it
   *  had read the call or not. */
  readonly passwords?: PasswordCalls;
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
 *  not be used, or the service closed it before it had taken the call, and said nothing. `noPassword`:
 *  the field of a password was empty, or gone. `notSame`: it did not hold the same as those that repeat
 *  it, or it is a new password and nothing does. */
export type NotSentReason = "noService" | "notAllowed" | "busy" | "tooLong" | "noConnection" | "stopped" | "noPassword" | "notSame";

/** The call was sent, and its end was not seen. `closed`: the service ended, was full, or would not
 *  say why. `unreadable`: what came is not an answer this app knows. */
export type UnknownReason = "closed" | "timeout" | "unreadable" | "tooLarge" | "stopped";

/** Whether the connection was closed with no answer, as a service that fails to start or is being
 *  started again closes those that wait for it: "not now". A read may be asked again after a pause; a
 *  person's action is not. */
export function isClosed(result: ServiceResult<unknown>): boolean {
  return result.kind === "unknown" ? result.reason === "closed" : result.kind === "notSent" && result.reason === "noConnection";
}

export interface CallOptions {
  /** Ends the wait when aborted: nothing is delivered after. */
  readonly signal?: AbortSignal;
}

/** A call's connection, kept after its answer for a second call that the service takes on it alone. */
export interface HeldCall {
  /** Sends `method`, with no parameters, on the same connection and waits for its one answer, with no time
   *  limit. `notSent`: the connection was gone already, so the service never had it. Once only. */
  readonly send: <R>(method: ServiceMethod<Record<string, never>, R>) => Promise<ServiceResult<R>>;
  /** Closes the connection. */
  readonly close: () => void;
  /** Resolves if the service ends the connection before `send` or `close`. */
  readonly lapsed: Promise<void>;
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

/** Asks once and waits for the one answer. It rejects never, but at a password that is not given as the
 *  call takes it: a mistake in the app's code.
 *
 *  The call belongs to whoever makes it, and to no component: with its page closed it goes on, and only
 *  `signal` stops the wait. */
export function callService<P extends object, R>(method: ServiceMethod<P, R>, parameters: P, options: CallOptions = {}): Promise<ServiceResult<R>> {
  return ask(method, parameters, options.signal, undefined);
}

/** `callService`, where the answer is half of the work: once it is done, `held` is the connection it came on.
 *  Whoever has it closes it. It closes by itself when `signal` aborts before `send`. */
export async function callServiceHolding<P extends object, R>(
  method: ServiceMethod<P, R>, parameters: P, options: CallOptions = {},
): Promise<{ readonly result: ServiceResult<R>; readonly held?: HeldCall }> {
  let held: HeldCall | undefined;
  const result = await exchange(method, parameters, options.signal, undefined, {
    keep: (socket) => { held = holdOn(socket, method.service.interface, options.signal); },
  });
  return { result, held };
}

function holdOn(socket: Socket, interfaceName: string, signal: AbortSignal | undefined): HeldCall {
  let isSpent = false;
  let isGone = false;
  let onGone = () => {};
  let lapse = () => {};
  const lapsed = new Promise<void>((resolve) => { lapse = resolve; });
  const gone = () => {
    if (isGone) return;
    isGone = true;
    signal?.removeEventListener("abort", close);
    socket.destroy();
    if (!isSpent) lapse();
    onGone();
  };
  const close = () => {
    isSpent = true;
    gone();
  };
  socket.on("error", () => {});
  socket.on("end", gone);
  socket.on("close", gone);
  signal?.addEventListener("abort", close);
  if (signal?.aborted) close();

  return {
    lapsed,
    close,
    send: <R>(method: ServiceMethod<Record<string, never>, R>) => new Promise<ServiceResult<R>>((resolve) => {
      if (isGone || isSpent) return resolve({ kind: "notSent", reason: "noConnection" });
      isSpent = true;
      signal?.removeEventListener("abort", close);
      let isOver = false;
      let isUntaken = false;
      let taken = Buffer.alloc(0);
      const end = (result: ServiceResult<R>) => {
        if (isOver) return;
        isOver = true;
        gone();
        resolve(result);
      };
      onGone = () => end(isUntaken ? { kind: "notSent", reason: "noConnection" } : { kind: "unknown", reason: "closed" });
      socket.on("data", (data: Buffer) => {
        if (isOver) return;
        taken = Buffer.concat([taken, data]);
        const zero = taken.indexOf(0);
        if (zero < 0) {
          if (taken.length > MAX_ANSWER_BYTES) end({ kind: "unknown", reason: "tooLarge" });
          return;
        }
        try {
          const answer: unknown = JSON.parse(taken.subarray(0, zero).toString("utf8"));
          if (!isAnswer(answer) || answer.continues === true) return end({ kind: "unknown", reason: "unreadable" });
          const given = answer.parameters ?? {};
          if (answer.error !== undefined) return end({ kind: "failed", error: answer.error, parameters: given });
          end({ kind: "done", value: method.read(given) });
        } catch {
          end({ kind: "unknown", reason: "unreadable" });
        }
      });
      socket.write(JSON.stringify({ method: `${interfaceName}.${method.method}`, parameters: {} }) + "\0", (error) => {
        if (!error) return;
        isUntaken = true;
        gone();
      });
    }),
  };
}

/** Asks once, and gives each answer before the last to `onProgress`. It rejects only with what
 *  `onProgress` throws, and at a method that takes passwords, which is called once. */
export async function followService<P extends object, R>(method: ServiceMethod<P, R>, parameters: P, options: FollowOptions<R>): Promise<ServiceResult<R>> {
  if (method.passwords) throw new Error(`${method.method} takes a password: ask with callService`);
  return ask(method, parameters, options.signal, options.onProgress);
}

export function socketPath(socket: ServiceSocket): string | undefined {
  if ("path" in socket) return socket.path;
  const folder = process.env.XDG_RUNTIME_DIR;
  return folder ? `${folder}/${socket.perPerson}` : undefined;
}

export function notSentReason(code: string | undefined): NotSentReason {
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

/** Whether an answer's own fields are of the kinds that they have to be. One that they are not says nothing
 *  that can be relied on, least of all that a call is done. */
export function isAnswer(v: unknown): v is { readonly error?: string; readonly parameters?: Record<string, unknown> | null; readonly continues?: boolean } {
  return isRecord(v)
    && (v.error === undefined || typeof v.error === "string")
    && (v.parameters == null || isRecord(v.parameters))
    && (v.continues === undefined || typeof v.continues === "boolean");
}

/** What a service answers to a name it does not know. Ours say `MethodNotFound` for both. */
const NOT_KNOWN_THERE: readonly string[] = ["org.varlink.service.InterfaceNotFound", "org.varlink.service.MethodNotFound"];

/** What becomes of the connection of a call that is done. */
export interface Kept {
  /** Takes it over, at once, with the bytes that came after the answer in the same read. */
  readonly keep: (socket: Socket, rest: Buffer) => void;
  /** The call asks for the connection to be a stream after its answer. */
  readonly isUpgraded?: boolean;
}

/** One call, and once more by the service's former name if it does not know the new one. */
export async function ask<P extends object, R>(
  method: ServiceMethod<P, R>, parameters: P, signal: AbortSignal | undefined, onProgress: ((value: R) => void) | undefined,
  kept?: Kept,
): Promise<ServiceResult<R>> {
  const result = await exchange(method, parameters, signal, onProgress, kept);
  const { formerInterface, ...service } = method.service;
  if (!formerInterface || result.kind !== "failed" || !NOT_KNOWN_THERE.includes(result.error)) return result;
  return exchange({ ...method, service: { ...service, interface: formerInterface } }, parameters, signal, onProgress, kept);
}

function exchange<P extends object, R>(
  method: ServiceMethod<P, R>, parameters: P, signal: AbortSignal | undefined, onProgress: ((value: R) => void) | undefined,
  kept?: Kept,
): Promise<ServiceResult<R>> {
  const { service, read, passwords, maxBytes = MAX_ANSWER_BYTES } = method;
  const timeoutMs = passwords ? undefined : method.timeoutMs ?? (onProgress ? SILENCE_MS : CALL_MS);
  const path = socketPath(service.socket);
  const name = `${service.interface}.${method.method}`;
  const call = Buffer.from(passwords ? "" : JSON.stringify({ method: name, parameters, ...(onProgress && { more: true }), ...(kept?.isUpgraded && { upgrade: true }) }) + "\0");
  if (call.length - 1 > MAX_CALL_BYTES) return Promise.resolve({ kind: "notSent", reason: "tooLong" });
  if (signal?.aborted) return Promise.resolve({ kind: "notSent", reason: "stopped" });
  // (The native part writes such a call, before this side has the connection.)
  if (passwords && service.peer) throw new Error(`${method.method} takes a password: it cannot check who listens`);
  if (path === undefined) return Promise.resolve({ kind: "notSent", reason: "noService" });

  const { Socket, createConnection } = process.getBuiltinModule("node:net");
  return new Promise((resolve, reject) => {
    const started = performance.now();
    let socket: Socket | undefined;
    let retry: ReturnType<typeof setTimeout> | undefined;
    let isSent = false;
    /** The write failed, so the service never had the call: it ends with its zero byte. */
    let isUntaken = false;
    let isOver = false;
    let clearPasswords: (() => void) | undefined;
    /** Wipes the recovery key that came and has no owner yet: the call's end as done hands it on. */
    let dropKey: (() => void) | undefined;
    const emptyFields = (clear: (() => void) | undefined) => {
      try {
        clear?.();
      } catch (error) {
        console.error("the fields of a call's passwords were not emptied:", error);
      }
    };

    const end = (settle: () => void, isKept = false) => {
      if (isOver) return;
      isOver = true;
      clearTimeout(wait);
      clearTimeout(retry);
      signal?.removeEventListener("abort", stop);
      if (!isKept) socket?.destroy();
      settle();
      dropKey?.();
    };
    const finish = (result: ServiceResult<R>) => {
      const isKept = !isOver && kept !== undefined && result.kind === "done" && socket !== undefined;
      if (isKept) kept.keep(socket!, after);
      if (result.kind === "done" && !isOver) dropKey = undefined;
      end(() => {
        resolve(result);
        if (result.kind !== "done") return;
        // Before the caller goes on, which is after this turn. The call is done whatever comes of this.
        emptyFields(clearPasswords);
      }, isKept);
    };
    // Without an answer, a call that was never taken is not one that may have been acted on.
    const lose = (reason: UnknownReason) => finish(isUntaken ? { kind: "notSent", reason: "noConnection" } : { kind: "unknown", reason });
    const stop = () => (isSent ? lose("stopped") : finish({ kind: "notSent", reason: "stopped" }));
    // (A timer given Infinity fires at once.)
    const wait = timeoutMs === undefined || timeoutMs === Infinity
      ? undefined
      : setTimeout(() => (isSent ? lose("timeout") : finish({ kind: "notSent", reason: "busy" })), timeoutMs);
    signal?.addEventListener("abort", stop);

    const take = (message: Buffer) => {
      let value: R;
      let isLast: boolean;
      try {
        const answer: unknown = JSON.parse(message.toString("utf8"));
        if (!isAnswer(answer)) return lose("unreadable");
        const given = answer.parameters ?? {};
        if (answer.error !== undefined) return finish({ kind: "failed", error: answer.error, parameters: given });
        isLast = answer.continues !== true;
        if (!isLast && !onProgress) return lose("unreadable");
        value = read(given);
      } catch {
        return lose("unreadable");
      }
      if (isLast) return finish({ kind: "done", value });
      if (method.isSubscription) clearTimeout(wait);
      else wait?.refresh();
      try {
        onProgress?.(value);
      } catch (error) {
        end(() => reject(error));
      }
    };

    // What the last read holds after the answer: a stream's first bytes.
    let after: Buffer = Buffer.alloc(0);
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
        after = rest;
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

    const connectWithPasswords = async (calls: PasswordCalls) => {
      // From here on it may go out: whoever stops waiting now does not know.
      isSent = true;
      const { connection, reason, errno, clear, drop, answer } = await calls.send(name, parameters, signal);
      // Nobody waits any more: what came has no owner.
      if (isOver) drop();
      else dropKey = drop;
      if (connection === undefined) {
        // Of a call that makes a key, an answer with none comes without the connection, which is closed.
        if (answer !== undefined) return onData(Buffer.from(`${answer}\0`));
        const code = errno ? process.getBuiltinModule("node:util").getSystemErrorName(-errno) : undefined;
        return finish({ kind: "notSent", reason: reason && reason !== "noConnection" ? reason : notSentReason(code) });
      }
      try {
        // Of a descriptor that is none for it, it throws and leaves it open.
        socket = new Socket({ fd: connection });
      } catch {
        process.getBuiltinModule("node:fs").close(connection, () => {});
        return lose("closed");
      }
      if (isOver) {
        // It went out, and nobody waits for it any more.
        emptyFields(clear);
        return void socket.destroy();
      }
      clearPasswords = clear;
      socket.on("data", onData);
      socket.on("error", () => lose("closed"));
      socket.on("close", () => lose("closed"));
      // Of a call that makes a recovery key, the native part has read the answer.
      if (answer !== undefined) onData(Buffer.from(`${answer}\0`));
    };

    const connect = () => {
      const s = createConnection(path);
      socket = s;
      s.on("connect", () => {
        if (service.peer && !service.peer(s)) return finish({ kind: "notSent", reason: "notAllowed" });
        isSent = true;
        s.write(call, (error) => {
          if (error && !isOver) readWhatLies(s);
        });
      });
      s.on("data", onData);
      s.on("error", (error: NodeJS.ErrnoException) => {
        if (isSent) return lose("closed");
        // A service whose queue is full (EAGAIN) is asked again in a moment.
        if (error.code !== "EAGAIN" || performance.now() - started >= FULL_MS) {
          return finish({ kind: "notSent", reason: notSentReason(error.code) });
        }
        if (!isOver) retry = setTimeout(connect, FULL_PAUSE_MS);
      });
      s.on("close", () => {
        if (isSent) lose("closed");
      });
    };
    if (passwords) connectWithPasswords(passwords).catch((error: unknown) => end(() => reject(error)));
    else connect();
  });
}

// A call to a service that turns its connection into a stream of bytes, both ways (T2723): Varlink's
// `upgrade`. The call and its answer are serviceCall.ts's. Every byte after the answer is the
// stream's, those that came in the same read too, and nothing here knows what they mean.
//
// Neither direction can grow without end. What the other side sends is read only as far as
// HELD_BYTES ahead of the app: then the socket is left alone, and the other side is held. What the
// app writes waits for the other side, and above WAITING_BYTES a write is not taken.
//
// A service that has gone fails the next write, and Node destroys the socket at once, with what was
// not read yet. So that is read first, from the descriptor, as for a call that was refused.
import type { Socket } from "node:net";
import { ask, type CallOptions, type ServiceMethod, type ServiceResult } from "./serviceCall.ts";

/** Why nothing more comes. `ended`: the other side closed the connection, and all it had sent has been
 *  read. A service that was killed can look the same, so whether it meant to is for what was sent to
 *  say. `lost`: the connection broke, and bytes may be missing in either direction. `closed`: it was
 *  closed from here. */
export type StreamEnd = { readonly kind: "ended" } | { readonly kind: "lost" } | { readonly kind: "closed" };

/** The next bytes, cut wherever the connection cut them, or the end. */
export type StreamRead = { readonly kind: "bytes"; readonly bytes: Uint8Array } | StreamEnd;

/** What became of a write. `written`: the system has taken it, which does not say that the other side
 *  has read it. `full`: none of it was taken, since too much waits already. `over`: the stream has
 *  ended, and how much of it got there is not known. */
export type StreamWrite = "written" | "full" | "over";

export interface ServiceStream {
  /** Waits for the next bytes. After the end it gives the end, each time. One read at a time: a second
   *  one beside it throws. Not reading holds the other side back. */
  readonly read: () => Promise<StreamRead>;
  /** Sends a copy of `bytes`, whole or not at all when it says `full`. Writes arrive in their order.
   *  Waiting for each one holds a fast writer to the other side's pace. */
  readonly write: (bytes: Uint8Array) => Promise<StreamWrite>;
  /** Closes the connection at once. What was not written or not read is dropped. */
  readonly close: () => void;
}

/** `open`: the service answered, and the connection is `stream`, which whoever has it closes. The
 *  other kinds are a call's, and there is no stream. */
export type StreamResult<R> =
  | { readonly kind: "open"; readonly value: R; readonly stream: ServiceStream }
  | Exclude<ServiceResult<R>, { readonly kind: "done" }>;

/** How much is read before the app has asked for it. */
const HELD_BYTES = 256 * 1024;
/** How much of the app's own may wait to be written before one more write is refused. */
const WAITING_BYTES = 1 << 20;
/** The most taken from the socket of a service that has gone: more than any socket holds. */
const LAST_BYTES = 4 << 20;

/** Calls `method` and asks for the connection as a stream. The method's `timeoutMs` and `maxBytes` are
 *  for the answer: the stream has no time limit. Aborting `signal` gives up the call, or closes the
 *  stream. */
export async function openServiceStream<P extends object, R>(
  method: ServiceMethod<P, R>, parameters: P, options: CallOptions = {},
): Promise<StreamResult<R>> {
  if (method.passwords) throw new Error(`${method.method} takes a password: ask with callService`);
  let stream: ServiceStream | undefined;
  const result = await ask(method, parameters, options.signal, undefined, {
    isUpgraded: true,
    keep: (socket, rest) => { stream = streamOn(socket, rest, options.signal); },
  });
  if (result.kind !== "done") return result;
  return { kind: "open", value: result.value, stream: stream! };
}

function streamOn(socket: Socket, first: Buffer, signal: AbortSignal | undefined): ServiceStream {
  // What has come and the app has not read, in order.
  const held: Buffer[] = [];
  let heldBytes = 0;
  let end: StreamEnd | undefined;
  let reader: ((read: StreamRead) => void) | undefined;
  /** The writes that have not been answered. */
  const writes = new Set<(said: StreamWrite) => void>();

  const next = (): StreamRead | undefined => {
    const bytes = held.shift();
    if (!bytes) return end;
    heldBytes -= bytes.length;
    if (heldBytes < HELD_BYTES && !end) socket.resume();
    return { kind: "bytes", bytes };
  };
  const wake = () => {
    if (!reader) return;
    const read = next();
    if (!read) return;
    const waiting = reader;
    reader = undefined;
    waiting(read);
  };
  const take = (bytes: Buffer) => {
    if (bytes.length === 0) return;
    held.push(bytes);
    heldBytes += bytes.length;
    wake();
    if (heldBytes >= HELD_BYTES) socket.pause();
  };
  const finish = (kind: StreamEnd["kind"]) => {
    if (end) return;
    end = { kind };
    signal?.removeEventListener("abort", close);
    socket.destroy();
    for (const answer of writes) answer("over");
    writes.clear();
    wake();
  };
  const close = () => {
    held.length = 0;
    heldBytes = 0;
    // Also after the other side's end: what was not read is dropped here too.
    if (end) end = { kind: "closed" };
    else finish("closed");
  };
  // At a failed write, before Node destroys the socket: see the head of this file.
  const fail = (error: NodeJS.ErrnoException) => {
    if (end) return;
    if (socket.readableLength > 0) socket.read();
    let isAllRead = false;
    try {
      const { readSync } = process.getBuiltinModule("node:fs");
      const fd = (socket as Socket & { readonly _handle?: { readonly fd?: number } })._handle?.fd;
      const buffer = Buffer.alloc(65536);
      for (let taken = 0; fd !== undefined && !isAllRead && taken < LAST_BYTES;) {
        const n = readSync(fd, buffer);
        isAllRead = n === 0;
        taken += n;
        take(Buffer.from(buffer.subarray(0, n)));
      }
    } catch {
      // Reset, or nothing more lies there while the other side lives: not all of it is known.
    }
    finish(error.code === "EPIPE" && isAllRead ? "ended" : "lost");
  };

  // The call's own reader goes: from here on the bytes are the stream's.
  socket.removeAllListeners("data");
  socket.on("data", take);
  socket.on("end", () => finish("ended"));
  socket.on("error", () => finish("lost"));
  socket.on("close", () => finish("lost"));
  signal?.addEventListener("abort", close);
  take(Buffer.from(first));
  if (signal?.aborted) close();

  return {
    close,
    read: () => {
      if (reader) throw new Error("a stream is read by one read at a time");
      const read = next();
      return read ? Promise.resolve(read) : new Promise((resolve) => { reader = resolve; });
    },
    write: (bytes) => {
      if (end || !socket.writable) return Promise.resolve("over");
      if (socket.writableLength >= WAITING_BYTES) return Promise.resolve("full");
      return new Promise((resolve) => {
        writes.add(resolve);
        socket.write(Buffer.from(bytes), (error) => {
          if (error) return fail(error);
          if (writes.delete(resolve)) resolve("written");
        });
      });
    },
  };
}

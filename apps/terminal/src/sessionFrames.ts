// The byte stream after com.rougeos.Environments.Attach (T507, spec 43).
// See os/services/environments/src/frame.rs and src/session/keeper.rs.
const INPUT = 0;
const OUTPUT = 1;
const RESIZE = 2;
const DETACH = 3;
const ENDED = 4;
const SIZE = 5;
const REPLAYED = 6;

const HEADER = 5;
const MAX_INPUT = 1 << 20;
// The holder and the relay split output at 64 KiB, including replay.
const MAX_OUTPUT = 1 << 16;

export type SessionEvent =
  | { readonly kind: "size"; readonly rows: number; readonly columns: number; readonly isReplay: boolean }
  | { readonly kind: "output"; readonly bytes: Uint8Array; readonly isReplay: boolean }
  | { readonly kind: "replayed" }
  | { readonly kind: "ended"; readonly waitStatus: number }
  | { readonly kind: "disconnected" };

/** One reader per attachment. During replay the control may draw but must never reply.
 * Await each push before supplying another chunk. A synchronous sink consumes it inline.
 * A malformed frame or a lost stream calls for listing sessions again. Only ENDED proves exit. */
export function sessionReader(onEvent: (event: SessionEvent) => void | Promise<void>) {
  const header = new Uint8Array(HEADER);
  const view = new DataView(header.buffer);
  let phase: "initial" | "replay" | "live" | "closed" = "initial";
  let target = header;
  let filled = 0;

  function disconnect() {
    if (phase !== "closed") {
      phase = "closed";
      return onEvent({ kind: "disconnected" });
    }
  }

  function accepts(kind: number, length: number) {
    switch (kind) {
      case SIZE:
        // A replay can change size before any run of output, and once more
        // at the end to set the size currently in force.
        return length === 4;
      case OUTPUT:
        return phase !== "initial" && length <= MAX_OUTPUT;
      case REPLAYED:
        return phase === "replay" && length === 0;
      case ENDED:
        return phase === "live" && length === 4;
      default:
        return false;
    }
  }

  function deliver(kind: number, bytes: Uint8Array) {
    switch (kind) {
      case SIZE: {
        const grid = new DataView(bytes.buffer);
        const rows = grid.getUint16(0, true);
        const columns = grid.getUint16(2, true);
        if (!rows || !columns) {
          return disconnect();
        }
        if (phase === "initial") {
          phase = "replay";
        }
        return onEvent({ kind: "size", rows, columns, isReplay: phase === "replay" });
      }
      case OUTPUT:
        return onEvent({ kind: "output", bytes, isReplay: phase === "replay" });
      case REPLAYED:
        phase = "live";
        return onEvent({ kind: "replayed" });
      case ENDED:
        phase = "closed";
        return onEvent({ kind: "ended", waitStatus: new DataView(bytes.buffer).getUint32(0, true) });
    }
  }

  async function push(bytes: Uint8Array) {
    let at = 0;
    while (at < bytes.length && phase !== "closed") {
      const count = Math.min(bytes.length - at, target.length - filled);
      target.set(bytes.subarray(at, at + count), filled);
      filled += count;
      at += count;
      if (filled < target.length) {
        return;
      }
      filled = 0;
      const kind = view.getUint8(0);
      if (target === header) {
        const length = view.getUint32(1, true);
        if (!accepts(kind, length)) {
          return disconnect();
        }
        target = new Uint8Array(length);
        if (length > 0) {
          continue;
        }
      }
      const payload = target;
      target = header;
      const pending = deliver(kind, payload);
      if (pending && typeof pending.then === "function") await pending;
    }
  }

  function close() {
    phase = "closed";
  }

  return { push, disconnect, close };
}

function frame(kind: number, length: number) {
  const bytes = new Uint8Array(HEADER + length);
  bytes[0] = kind;
  new DataView(bytes.buffer).setUint32(1, length, true);
  return bytes;
}

/** Send a large paste a frame at a time as the connection accepts it. */
export function* inputFrames(input: Uint8Array) {
  for (let at = 0; at < input.length; at += MAX_INPUT) {
    const part = input.subarray(at, at + MAX_INPUT);
    const bytes = frame(INPUT, part.length);
    bytes.set(part, HEADER);
    yield bytes;
  }
}

export function resizeFrame(rows: number, columns: number) {
  if (![rows, columns].every(n => Number.isInteger(n) && n > 0 && n <= 0xffff)) {
    throw new RangeError("Invalid terminal size");
  }
  const bytes = frame(RESIZE, 4);
  const size = new DataView(bytes.buffer, HEADER);
  size.setUint16(0, rows, true);
  size.setUint16(2, columns, true);
  return bytes;
}

export function detachFrame() {
  return frame(DETACH, 0);
}

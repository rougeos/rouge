// Files tells the dock the state of Trash (T2884): one call, ReportTrash, on the dock's socket,
// whose connection then carries each state, one JSON object and a zero byte. The other end is
// checked before a byte is written.
import { setTimeout } from "node:timers/promises";
import type { PeerCheck } from "@rouge-kit/react/socket-peer";
import { openServiceStream, type ServiceMethod, type ServiceStream } from "@rouge-kit/system";
import type { TrashState, TrashStatus } from "./trashStatus.ts";

// A connection that was refused or lost is tried again after a pause that doubles.
const FIRST_PAUSE = 1000;
const LONGEST_PAUSE = 30_000;
// One open this long has held, and the next pause is the first one again.
const HELD = 10_000;
// An older dock, which has no such call. Nothing is asked again until Files starts anew.
const NOT_KNOWN: readonly string[] = ["org.varlink.service.InterfaceNotFound", "org.varlink.service.MethodNotFound"];

/** Reports until the returned function is called. `peer` says who may be at the other end. */
export function reportTrash(trash: Pick<TrashStatus, "follow">, peer: PeerCheck): () => void {
  const stop = new AbortController();
  const { signal } = stop;
  const method: ServiceMethod<Record<string, never>, true> = {
    service: {
      interface: "com.rougeos.Dock",
      socket: { perPerson: "com.rougeos.Dock" },
      // The connection is not what keeps Files running.
      peer: socket => {
        socket.unref();
        return peer(socket);
      },
    },
    method: "ReportTrash",
    read: () => true,
  };

  const run = async () => {
    let pause = FIRST_PAUSE;
    while (!signal.aborted) {
      const opened = await openServiceStream(method, {}, { signal });
      if (opened.kind === "failed" && NOT_KNOWN.includes(opened.error)) return;
      if (opened.kind === "open") {
        const since = performance.now();
        await tell(opened.stream, trash);
        if (performance.now() - since >= HELD) pause = FIRST_PAUSE;
      }
      await setTimeout(pause, undefined, { signal, ref: false }).catch(() => {});
      pause = Math.min(pause * 2, LONGEST_PAUSE);
    }
  };
  void run();
  return () => stop.abort();
}

// Until the connection ends. While a write waits, only the newest state is kept.
async function tell(stream: ServiceStream, trash: Pick<TrashStatus, "follow">) {
  let newest: TrashState | undefined;
  let isWriting = false;
  const send = async () => {
    if (isWriting) return;
    isWriting = true;
    while (newest) {
      const state = newest;
      newest = undefined;
      if (await stream.write(Buffer.from(JSON.stringify(state) + "\0")) !== "written") break;
    }
    isWriting = false;
  };
  const unfollow = trash.follow(state => {
    newest = state;
    void send();
  });
  // Nothing is said to Files yet. Reading is how the end is seen.
  while ((await stream.read()).kind === "bytes") {}
  unfollow();
  stream.close();
}

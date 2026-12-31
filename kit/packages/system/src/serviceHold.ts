// One connection to a service of the system's, held for calls that follow one another on it (the
// leave service's Prepare and then its call). Messages and results are serviceCall.ts's; what
// differs is that the connection outlives an answer, and that its end is told.
//
// A call on a connection that has ended was never sent (`notSent`). One that was sent and whose
// answer the end cut off is `unknown`. Nothing is sent again from here.
import type { Socket } from "node:net";
import { isAnswer, notSentReason, socketPath, type NotSentReason, type ServiceMethod, type ServiceResult, type UnknownReason } from "./serviceCall.ts";

const MAX_ANSWER_BYTES = 1 << 20;
const SILENCE_MS = 30_000;

export interface HeldService {
  /** One call on the connection, with each answer before the last given to `onProgress`. One call at
   *  a time: the next once this one has resolved. */
  readonly follow: <P extends object, R>(method: ServiceMethod<P, R>, parameters: P, onProgress?: (value: R) => void) => Promise<ServiceResult<R>>;
  /** Resolves when the connection has ended, whoever ended it. */
  readonly ended: Promise<void>;
  readonly close: () => void;
}

export type HeldResult = { readonly kind: "held"; readonly held: HeldService } | { readonly kind: "notSent"; readonly reason: NotSentReason };

interface Waiting {
  readonly take: (message: Buffer) => void;
  readonly lose: (reason: UnknownReason) => void;
}

export function holdService(address: ServiceMethod<object, unknown>["service"], signal?: AbortSignal): Promise<HeldResult> {
  const path = socketPath(address.socket);
  if (signal?.aborted) return Promise.resolve({ kind: "notSent", reason: "stopped" });
  if (path === undefined) return Promise.resolve({ kind: "notSent", reason: "noService" });
  const { createConnection } = process.getBuiltinModule("node:net");

  return new Promise((resolve) => {
    let waiting: Waiting | undefined;
    let isEnded = false;
    let tellEnded: () => void = () => {};
    const ended = new Promise<void>((done) => (tellEnded = done));
    const socket: Socket = createConnection(path);

    const end = (reason: UnknownReason) => {
      if (isEnded) return;
      isEnded = true;
      socket.destroy();
      const cut = waiting;
      waiting = undefined;
      cut?.lose(reason);
      tellEnded();
    };

    const follow: HeldService["follow"] = <P extends object, R>(method: ServiceMethod<P, R>, parameters: P, onProgress?: (value: R) => void) =>
      new Promise<ServiceResult<R>>((answered) => {
        if (isEnded) return answered({ kind: "notSent", reason: "noConnection" });
        const timeoutMs = method.timeoutMs ?? SILENCE_MS;
        const wait = setTimeout(() => end("timeout"), timeoutMs);
        const finish = (result: ServiceResult<R>) => {
          clearTimeout(wait);
          waiting = undefined;
          answered(result);
        };
        waiting = {
          lose: (reason) => finish({ kind: "unknown", reason }),
          take: (message) => {
            let value: R;
            let isLast: boolean;
            try {
              const answer: unknown = JSON.parse(message.toString("utf8"));
              if (!isAnswer(answer)) return end("unreadable");
              const given = answer.parameters ?? {};
              if (answer.error !== undefined) return finish({ kind: "failed", error: answer.error, parameters: given });
              isLast = answer.continues !== true;
              value = method.read(given);
            } catch {
              return end("unreadable");
            }
            if (isLast) return finish({ kind: "done", value });
            wait.refresh();
            onProgress?.(value);
          },
        };
        socket.write(JSON.stringify({ method: `${method.service.interface}.${method.method}`, parameters, more: true }) + "\0");
      });

    let pieces: Buffer[] = [];
    let length = 0;
    socket.on("data", (data: Buffer) => {
      let rest = data;
      while (!isEnded && rest.length > 0) {
        const zero = rest.indexOf(0);
        const piece = zero < 0 ? rest : rest.subarray(0, zero);
        length += piece.length;
        if (length > MAX_ANSWER_BYTES) return end("tooLarge");
        pieces.push(piece);
        if (zero < 0) return;
        const message = Buffer.concat(pieces);
        pieces = [];
        length = 0;
        rest = rest.subarray(zero + 1);
        // A message nobody asked for is not one of this protocol.
        if (!waiting) return end("unreadable");
        waiting.take(message);
      }
    });
    socket.on("connect", () => {
      resolve({ kind: "held", held: { follow, ended, close: () => end("stopped") } });
    });
    socket.on("error", (error: NodeJS.ErrnoException) => {
      resolve({ kind: "notSent", reason: notSentReason(error.code) });
      end("closed");
    });
    socket.on("close", () => end("closed"));
    signal?.addEventListener("abort", () => {
      resolve({ kind: "notSent", reason: "stopped" });
      end("stopped");
    });
  });
}

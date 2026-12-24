// A stand-in for a service of the system's, for tests (@rouge-kit/system/testing; T817): it listens
// on a socket of its own in a temporary folder and answers each call as the test says, whole or cut
// anywhere. A canvas entry needs none of it: it fakes the controller (D209).
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { createServer, type Socket } from "node:net";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import type { ServiceAddress, ServiceMethod } from "./serviceCall.ts";

export interface FakeCall {
  /** The method, without the interface's name. */
  readonly method: string;
  readonly parameters: Record<string, unknown>;
  /** The caller takes several answers. */
  readonly isFollowed: boolean;
  /** Resolves when the caller has gone. */
  readonly left: Promise<void>;
  /** One answer before the last. */
  readonly progress: (parameters: object) => void;
  /** The last answer. */
  readonly answer: (parameters: object) => void;
  /** An error of the service's, by its name without the interface's. */
  readonly fail: (error: string, parameters?: object) => void;
  /** Bytes as they are: half an answer, two at once, or none. */
  readonly write: (bytes: string | Uint8Array) => void;
  readonly close: () => void;
}

export interface FakeService {
  /** The runtime folder that a person's service is in: XDG_RUNTIME_DIR for an app under test. */
  readonly folder: string;
  /** The calls that came, by method, in order. */
  readonly calls: readonly string[];
  /** `method`, asked of this fake. */
  readonly at: <P extends object, R>(method: ServiceMethod<P, R>) => ServiceMethod<P, R>;
  readonly stop: () => Promise<void>;
}

/** Starts a fake of `service`; `onCall` answers each call to its interface. */
export async function startFakeService(service: ServiceAddress, onCall: (call: FakeCall) => void): Promise<FakeService> {
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  const path = join(folder, "perPerson" in service.socket ? service.socket.perPerson : "service");
  await mkdir(dirname(path), { recursive: true });
  const calls: string[] = [];
  const open = new Set<Socket>();
  const server = createServer((socket) => {
    open.add(socket);
    const left = new Promise<void>((resolve) => socket.on("close", () => {
      open.delete(socket);
      resolve();
    }));
    socket.on("error", () => {});
    const send = (message: object) => socket.write(JSON.stringify(message) + "\0");
    let text = "";
    socket.setEncoding("utf8");
    socket.on("data", (data: string) => {
      text += data;
      const end = text.indexOf("\0");
      if (end < 0) return;
      const call = JSON.parse(text.slice(0, end)) as { method: string; parameters?: Record<string, unknown>; more?: boolean };
      text = "";
      if (!call.method.startsWith(`${service.interface}.`)) return send({ error: "org.varlink.service.MethodNotFound", parameters: {} });
      const method = call.method.slice(service.interface.length + 1);
      calls.push(method);
      onCall({
        method, parameters: call.parameters ?? {}, isFollowed: call.more === true, left,
        progress: (parameters) => send({ parameters, continues: true }),
        answer: (parameters) => send({ parameters }),
        fail: (error, parameters = {}) => send({ error: `${service.interface}.${error}`, parameters }),
        write: (bytes) => socket.write(bytes),
        close: () => socket.end(),
      });
    });
  });
  await new Promise<void>((resolve, reject) => {
    server.once("error", reject);
    server.listen(path, resolve);
  });
  return {
    folder, calls,
    at: (method) => ({ ...method, service: { ...method.service, socket: { path } } }),
    stop: async () => {
      for (const socket of open) socket.destroy();
      await new Promise((resolve) => server.close(resolve));
      await rm(folder, { recursive: true, force: true });
    },
  };
}

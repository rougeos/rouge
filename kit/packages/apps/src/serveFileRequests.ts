import { loadHost, log, type NativeHost, type NativeShown } from "@rouge-kit/react/platform";
import type { EntryIdentity } from "@rouge-kit/fs";
import { pathBytes, toFilePath, type FilePath } from "./filePath.ts";
import type { FileAnswer, FileRequest, FileRequestServer, Picked, PickedItem, PinnedChoice, PinResult } from "./fileRequests.ts";
import type { FileFilter } from "./matchFilters.ts";

/** The items of one answer. */
const MAX_ITEMS = 1000;

/** Shows other apps' Open and Save dialogs in this one, from now on. Called once, before the app's first render:
 *  requests that came earlier wait for it. Returns what removes it: new requests then wait, and those that
 *  `choose` was called for go on. */
export function serveFileRequests(server: FileRequestServer): () => void {
  const host = fileRequestHost();
  const turns = new Map<string, AbortController>();

  const choose = async (asked: NativeFileRequest) => {
    const { id } = asked;
    const ended = new AbortController();
    turns.set(id, ended);
    const choices = new WeakMap<PinnedChoice, number>();
    const request = readRequest(asked);
    let answer: FileAnswer | undefined;
    try {
      answer = await server.choose(request, {
        signal: ended.signal,
        pinChoice: picked => pin(host, request, picked, ended.signal, choices),
        releaseChoice: () => {
          // A request that came later may not have this one's id, but one that ended has nothing to let go.
          if (!ended.signal.aborted) host.releaseChoice(id);
        },
      });
    } catch (error) {
      log(`[apps] a file dialog failed: ${String((error as Error)?.stack ?? error)}`);
    }
    if (turns.get(id) === ended) turns.delete(id);
    // Nobody waits for it, whatever the app's code says now.
    if (ended.signal.aborted) return;
    ended.abort();
    const attempt = answer?.kind === "chosen" ? choices.get(answer.choice) ?? 0 : undefined;
    const outcome = answer?.kind === "chosen" || answer?.kind === "canceled" ? answer.kind : "failed";
    const said = host.settleFileRequest(id, outcome, attempt, answer?.kind === "chosen" ? answer.filter : undefined);
    if (said) log(`[apps] a file dialog's answer: ${said}`);
  };

  const number = host.serveFileRequests([...server.serves], json => {
    const event = JSON.parse(json) as NativeEvent;
    switch (event.event) {
      case "request":
        void choose(event.request);
        break;
      case "ended":
        turns.get(event.id)?.abort();
        break;
      case "alive":
        list(host, server, event.question);
        break;
    }
  });
  if (number === null) {
    throw new Error("serveFileRequests: this app serves them already; call what the first call returned before another");
  }
  return () => host.stopFileRequests(number);
}

type FileRequestHost = Required<Pick<
  NativeHost, "serveFileRequests" | "stopFileRequests" | "listFileRequests" | "settleFileRequest" | "releaseChoice" | "pinChoice"
>>;

function fileRequestHost(): FileRequestHost {
  const host = loadHost();
  if (!host.serveFileRequests) {
    throw new Error("serveFileRequests: the native module is older than @rouge-kit/apps; build it again");
  }
  return host as FileRequestHost;
}

/** Says which requests the app has. An app that cannot say is taken for one that hangs. */
function list(host: FileRequestHost, server: FileRequestServer, question: number) {
  try {
    const active = server.active();
    host.listFileRequests(question, active.map(({ id }) => id), active.map(({ isWaitingForPerson }) => isWaitingForPerson));
  } catch (error) {
    log(`[apps] the file dialogs could not be listed: ${String((error as Error)?.stack ?? error)}`);
  }
}

async function pin(
  host: FileRequestHost,
  request: FileRequest,
  { folder, folderIdentity, items }: Picked,
  signal: AbortSignal,
  choices: WeakMap<PinnedChoice, number>,
): Promise<PinResult> {
  if (items.length < 1 || items.length > most(request) || (request.kind === "saveSeveral" && items.length !== request.names.length)) {
    throw new RangeError(`pinChoice: ${items.length} items do not fit the request`);
  }
  const picked = {
    folder: pathBytes(folder),
    folderShown: shown(folderIdentity),
    names: items.map(nameBytes),
    shown: items.map(({ identity }) => shown(identity)),
    areFolders: request.kind === "open" && request.picks === "folders",
    mayBeNew: request.kind !== "open",
  };
  if (signal.aborted) return { kind: "superseded" };
  const { kind, items: which = [], attempt } = await host.pinChoice(request.id, picked);
  if (signal.aborted) return { kind: "superseded" };
  switch (kind) {
    case "pinned": {
      const choice = Object.freeze({}) as PinnedChoice;
      choices.set(choice, attempt!);
      return { kind, choice };
    }
    case "changed":
    case "notAllowed":
      return { kind, items: which };
    default:
      return { kind };
  }
}

function most(request: FileRequest): number {
  return request.kind === "saveSeveral" || (request.kind === "open" && request.allowsSeveral) ? MAX_ITEMS : 1;
}

function nameBytes({ name }: PickedItem): Uint8Array {
  if (typeof name !== "string") return name;
  const bytes = Buffer.from(name);
  if (bytes.toString() !== name) {
    throw new TypeError("a file's name holds half of a surrogate pair, which has no bytes: pass the name's own bytes");
  }
  return bytes;
}

function shown(identity: EntryIdentity): NativeShown {
  switch (identity.kind) {
    case "identified":
      return { identity: identity.identity };
    case "missing":
      return { isMissing: true };
    case "invalidName":
      throw new TypeError("pinChoice: an item's name is not one name in a folder");
    default:
      return {};
  }
}

type NativeEvent =
  | { readonly event: "request"; readonly request: NativeFileRequest }
  | { readonly event: "ended"; readonly id: string }
  | { readonly event: "alive"; readonly question: number };

/** A request as the native module has it (kit_core::file_requests::FileRequest): bytes are lists of numbers. */
interface NativeFileRequest {
  readonly id: string;
  readonly kind: FileRequest["kind"];
  readonly appId: string | null;
  readonly appName: string | null;
  readonly parent: string | null;
  readonly isModal: boolean;
  readonly title: string | null;
  readonly acceptLabel: string | null;
  readonly folder: readonly number[] | null;
  readonly picksFolders: boolean;
  readonly allowsSeveral: boolean;
  readonly filters: readonly FileFilter[];
  readonly filter: number | null;
  readonly name: string | null;
  readonly file: readonly number[] | null;
  readonly names: readonly (readonly number[])[];
}

function readRequest(asked: NativeFileRequest): FileRequest {
  const path = (bytes: readonly number[] | null): FilePath | undefined => bytes ? toFilePath(Uint8Array.from(bytes)) : undefined;
  const { id, isModal, filters } = asked;
  const filter = asked.filter ?? undefined;
  const any = {
    id,
    app: { id: asked.appId ?? undefined, name: asked.appName ?? undefined },
    parent: asked.parent === null ? undefined : { handle: asked.parent },
    isModal,
    title: asked.title ?? undefined,
    acceptLabel: asked.acceptLabel ?? undefined,
    folder: path(asked.folder),
  };
  switch (asked.kind) {
    case "open":
      return { ...any, kind: "open", picks: asked.picksFolders ? "folders" : "files", allowsSeveral: asked.allowsSeveral, filters, filter };
    case "save":
      return { ...any, kind: "save", name: asked.name ?? undefined, file: path(asked.file), filters, filter };
    case "saveSeveral":
      return { ...any, kind: "saveSeveral", names: asked.names.map(name => toFilePath(Uint8Array.from(name))) };
  }
}

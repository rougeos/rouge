import { loadHost, log, type NativeHost, type NativeShown } from "@rouge-kit/react/platform";
import type { EntryIdentity } from "@rouge-kit/fs";
import { pathBytes, toFilePath, type FilePath } from "./filePath.ts";
import type { FileAccess, FileAnswer, FileRequest, FileRequestServer, Picked, PickedItem, PinnedChoice, PinResult } from "./fileRequests.ts";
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
    // An id can come again once its request has ended.
    const isOn = () => turns.get(id) === ended;
    const choices = new WeakMap<PinnedChoice, number>();
    const request = readRequest(asked);
    let settled: Settled = ["failed"];
    try {
      const answer = await server.choose(request, {
        signal: ended.signal,
        pinChoice: async picked => (isOn() ? pin(host, request, picked, choices) : { kind: "superseded" }),
        releaseChoice: () => {
          if (isOn()) host.releaseChoice(id);
        },
      });
      settled = settledWith(answer, request, choices);
    } catch (error) {
      log(`[apps] a file dialog failed: ${String((error as Error)?.stack ?? error)}`);
    }
    if (!isOn()) return;
    turns.delete(id);
    const said = host.settleFileRequest(id, ...settled);
    if (said) log(`[apps] a file dialog's answer: ${said}`);
  };

  const number: number | null = host.serveFileRequests([...server.serves], json => {
    const event = JSON.parse(json) as NativeEvent;
    switch (event.event) {
      case "request": {
        // One that ended before this thread came to it is not there to take.
        const asked = host.takeFileRequest(number!, event.id);
        if (asked !== null) void choose(JSON.parse(asked) as NativeFileRequest);
        break;
      }
      case "ended": {
        const ended = turns.get(event.id);
        turns.delete(event.id);
        ended?.abort();
        break;
      }
      case "alive":
        list(host, server, number!, event.question);
        break;
    }
  });
  if (number === null) {
    throw new Error("serveFileRequests: this app serves them already; call what the first call returned before another");
  }
  return () => host.stopFileRequests(number);
}

type FileRequestHost = Required<Pick<
  NativeHost,
  | "serveFileRequests" | "stopFileRequests" | "takeFileRequest" | "listFileRequests" | "settleFileRequest" | "releaseChoice"
  | "pinChoice"
>>;

function fileRequestHost(): FileRequestHost {
  const host = loadHost();
  if (!host.takeFileRequest) {
    throw new Error("serveFileRequests: the native module is older than @rouge-kit/apps; build it again");
  }
  return host as FileRequestHost;
}

type Settled = [outcome: "chosen" | "canceled" | "failed", attempt?: number, filter?: number, access?: string];

/** An answer as the native module takes it. What it cannot take is found here, where it is the dialog's failure. */
function settledWith(answer: FileAnswer, request: FileRequest, choices: WeakMap<PinnedChoice, number>): Settled {
  if (answer.kind === "canceled") return ["canceled"];
  if (answer.kind !== "chosen") throw new TypeError("choose: the answer is neither a choice nor canceled");
  const { choice, filter, access } = answer;
  const filters = request.kind === "saveSeveral" ? [] : request.filters;
  const isKnown = typeof filter === "number" && filters[filter] !== undefined;
  if (filter !== undefined && !isKnown) log("[apps] a file dialog's answer: the filter in use is not one of the request's: it was left out");
  // What it means for this request is the native module's to say, as is any fault in it.
  return ["chosen", choices.get(choice) ?? 0, isKnown ? filter : undefined, typeof access === "string" ? access : undefined];
}

/** Says which requests the app has. Where its code cannot, the native module says what it knows of them. */
function list(host: FileRequestHost, server: FileRequestServer, number: number, question: number) {
  try {
    const active = server.active();
    host.listFileRequests(number, question, active.map(({ id }) => id), active.map(({ isWaitingForPerson }) => isWaitingForPerson));
  } catch (error) {
    log(`[apps] the file dialogs could not be listed: ${String((error as Error)?.stack ?? error)}`);
    host.listFileRequests(number, question);
  }
}

async function pin(
  host: FileRequestHost,
  request: FileRequest,
  { folder, folderIdentity, folderHeld, items }: Picked,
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
  // Read before any `await`, as the descriptors elsewhere: the native module takes each as the call is made.
  const held = [folderHeld, ...items.map(item => item.held)];
  const holds = held.map(one => one?.hold);
  const places = held.map(one => one?.index ?? 0);
  const { kind, items: which = [], attempt } = await host.pinChoice(request.id, picked, holds, places);
  switch (kind) {
    case "pinned": {
      const choice = Object.freeze({}) as PinnedChoice;
      choices.set(choice, attempt!);
      return { kind, choice };
    }
    case "changed":
    case "notAllowed":
    case "notReadable":
    case "nameRefused":
    case "noRoom":
    case "roomUnknown":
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
  | { readonly event: "request"; readonly id: string }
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
  readonly access: FileAccess | null;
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
      return {
        ...any,
        kind: "open",
        picks: asked.picksFolders ? "folders" : "files",
        allowsSeveral: asked.allowsSeveral,
        filters,
        filter,
        access: asked.access ?? undefined,
      };
    case "save":
      return { ...any, kind: "save", name: asked.name ?? undefined, file: path(asked.file), filters, filter };
    case "saveSeveral":
      return { ...any, kind: "saveSeveral", names: asked.names.map(name => toFilePath(Uint8Array.from(name))) };
  }
}

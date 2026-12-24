// What passes between an app that asks Files to show an item (showInFiles.ts) and Files, which
// answers (serveShowRequests.ts; README.md, "Show in Files").
import type { Identity } from "@rouge-kit/fs";
import type { FilePath } from "./filePath.ts";

/** An identity that `identifyEntries` gave. An item without one cannot be asked for. */
export type ProvenIdentity = Extract<Identity, { readonly kind: "identified" }>;

/** One item, as it was measured. */
export interface ShownItem {
  /** The path from Home of its folder, as exact bytes and never made from a label; "" for Home itself. */
  readonly folder: FilePath;
  /** Its name in that folder. */
  readonly name: FilePath;
  /** What `identifyEntries` said of the folder and of the item when they were measured. */
  readonly was: { readonly folder: ProvenIdentity; readonly item: ProvenIdentity };
}

/** What Files' code says of a request. */
export type ShowAnswer =
  /** A frame with the item selected and in view was presented. */
  | { readonly kind: "shown" }
  /** The folder or the item is gone, or is another one now. */
  | { readonly kind: "changed" }
  /** Nothing proves which item is there, or the folder could not be read. */
  | { readonly kind: "unconfirmed"; readonly reason: "noProof" };

/** What the one who asked hears. */
export type ShowResult =
  | ShowAnswer
  /** Nothing was done. `notInHome`: the folder leads out of Home. `notAllowed`: this app is in a sandbox, or cannot be told.
   *  `busy`: another request is under way. `notSupported`: this Files does not know the request. */
  | { readonly kind: "refused"; readonly reason: "notInHome" | "notAllowed" | "busy" | "notSupported" }
  /** Not known: Files may still show it. It did not start or answer in time, quit, or presented no frame
   *  of that visit. */
  | { readonly kind: "unconfirmed"; readonly reason: "noAnswer" };

/** What belongs to one request, from the call of the handler until it settles. */
export interface ShowTurn {
  /** Aborted when nobody waits for the answer any more. */
  readonly signal: AbortSignal;
  /** Brings a window forward, with the press of the one who asked: the one with this `id`, at once or
   *  as it opens, or with none the one used last, else the next that opens. Only once the folder and the
   *  item are the measured ones: until this is called, nothing of the app's windows has moved. It does
   *  nothing once the request has ended or its time is over. */
  readonly comeForward: (window?: string) => void;
}

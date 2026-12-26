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
  /** Nothing proves which item is there, or the folder could not be read (`noProof`). The visit was not
   *  seen to happen: another one took its place before its frame (`noAnswer`). */
  | { readonly kind: "unconfirmed"; readonly reason: "noProof" | "noAnswer" };

/** What the one who asked hears. `unconfirmed` with `noAnswer` is also said when Files did not start or
 *  answer in time, or quit: it may still show the item. */
export type ShowResult =
  | ShowAnswer
  /** Nothing was done. `notInHome`: the folder leads out of Home. `notAllowed`: this app is in a sandbox, or cannot be told.
   *  `busy`: another request is under way. `notSupported`: this Files does not know the request. */
  | { readonly kind: "refused"; readonly reason: "notInHome" | "notAllowed" | "busy" | "notSupported" };

/** What belongs to one request, from the call of the handler until it settles. */
export interface ShowTurn {
  /** Aborted when nobody waits for the answer any more. */
  readonly signal: AbortSignal;
  /** Brings a window forward, with the press of the one who asked: the one with this `id`, at once or
   *  as it opens, or with none the one used last, else the next that opens. Only once the folder and the
   *  item are the measured ones: until this is called, nothing of the app's windows has moved. A window
   *  comes forward for a request only with that request's own token, while it lives: without a press,
   *  none does. So answer only after the frame that shows the row: an answer at once ends the request,
   *  maybe before the window was raised. False: nobody waits for the answer any more, so move nothing. */
  readonly comeForward: (window?: string) => boolean;
}

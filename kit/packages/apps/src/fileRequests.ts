// What passes between the app that shows other apps' Open and Save dialogs and the framework
// (serveFileRequests.ts; README.md, "Dialogs for other apps").
import type { EntryIdentity, HeldItem, Identity } from "@rouge-kit/fs";
import type { WindowParent } from "@rouge-kit/react";
import type { FilePath } from "./filePath.ts";
import type { FileFilter } from "./matchFilters.ts";

export interface FileRequestServer {
  /** What the app can show. The rest is refused before `choose` hears of it. */
  readonly serves: readonly Served[];
  /** Called once for each request. It settles with what the person did. A rejection is a failure. */
  readonly choose: (request: FileRequest, turn: RequestTurn) => Promise<FileAnswer>;
  /** The requests that the app has: those it works on and those whose dialog the person has. One that is not in it
   *  for 15 seconds is ended by the desktop. If it throws, they stand as it last said. */
  readonly active: () => readonly ActiveRequest[];
}

export interface ActiveRequest {
  readonly id: string;
  /** The dialog is on the screen and the person has it, from its first picture until it closes: also while
   *  `pinChoice` runs, for Cancel works meanwhile. The person has no time limit. The app's own work before and after
   *  has one. */
  readonly isWaitingForPerson: boolean;
}

export type Served =
  | "openFiles" | "openSeveralFiles" | "openFolders" | "openSeveralFolders" | "save" | "saveSeveral"
  /** Requests that have filters, of whatever kind. */
  | "filters"
  /** The choice between reading only and saving (`OpenRequest.access`). Without it no request is refused: `choose`
   *  is not told of the choice, and the app that asked gets what the choice begins with. */
  | "access";

/** What the app that asked may do with what it is given: read it and save into it, or read it only. */
export type FileAccess = "save" | "read";

/** What belongs to one request, from the call of `choose` until it settles. */
export interface RequestTurn {
  /** Aborted when nobody waits for the answer any more: close the dialog. Nothing says why. Not aborted when
   *  `choose` settles by itself. */
  readonly signal: AbortSignal;
  /** What the person confirmed: opens the folder, looks at each item in it, and holds the choice if all are still
   *  what the dialog showed. It sends nothing. A new call lets go of what the last one held, at once. Many items
   *  on a slow disk can take up to 30 seconds. */
  readonly pinChoice: (picked: Picked) => Promise<PinResult>;
  /** Lets go of what is held, and gives up a `pinChoice` under way: the person went back to choosing. */
  readonly releaseChoice: () => void;
}

export type FileRequest = OpenRequest | SaveRequest | SaveSeveralRequest;

interface AnyRequest {
  /** Never the same twice while the app runs. */
  readonly id: string;
  /** Who asks, by the portal's word. The name is that of the installed app: safe to show. None: the app gave no
   *  id, or none is installed under it. */
  readonly app: { readonly id: string | undefined; readonly name: string | undefined };
  /** The asking window: for the `parent` of the dialog's `<Window>`. None: the dialog is one of its own. */
  readonly parent: WindowParent | undefined;
  /** Whether the dialog holds the asking window: for the `isModal` of its `<Window>`. */
  readonly isModal: boolean;
  /** The app's own words, cleaned and cut. None: this app's own. */
  readonly title: string | undefined;
  readonly acceptLabel: string | undefined;
  /** Where to begin. Not checked: it may be missing. */
  readonly folder: FilePath | undefined;
}

export interface OpenRequest extends AnyRequest {
  readonly kind: "open";
  readonly picks: "files" | "folders";
  readonly allowsSeveral: boolean;
  readonly filters: readonly FileFilter[];
  /** The filter to begin with: its index in `filters`. None: the app named none of them. */
  readonly filter: number | undefined;
  /** The person has the choice between the two, and it begins with this one. None: there is no choice. Then show
   *  none, and say nothing of reading only. */
  readonly access: FileAccess | undefined;
}

export interface SaveRequest extends AnyRequest {
  readonly kind: "save";
  /** One name, never a path. */
  readonly name: string | undefined;
  /** The file that is being saved again. */
  readonly file: FilePath | undefined;
  readonly filters: readonly FileFilter[];
  readonly filter: number | undefined;
}

/** One folder for several files, whose names the app gives: each one name, and none twice. */
export interface SaveSeveralRequest extends AnyRequest {
  readonly kind: "saveSeveral";
  readonly names: readonly FilePath[];
}

export type FileAnswer =
  | {
    readonly kind: "chosen";
    readonly choice: PinnedChoice;
    /** The filter in use: its index in the request's. */
    readonly filter: number | undefined;
    /** What the person left the choice at, where the request has `access`. Left out there, the app can only read. */
    readonly access?: FileAccess;
  }
  | { readonly kind: "canceled" };

export interface Picked {
  readonly folder: FilePath;
  /** What `identifyEntries` said of the folder when it was shown. */
  readonly folderIdentity: Identity;
  /** The folder as the dialog holds it (`holdEntries`): see `PickedItem.held`. */
  readonly folderHeld?: HeldItem;
  /** One, unless the request allows several. For several names to save, one for each, in their order. */
  readonly items: readonly PickedItem[];
}

export interface PickedItem {
  /** Its name in the folder, or "" for the folder itself. */
  readonly name: FilePath;
  /** What `identifyEntries` said of it when the person selected it: `missing` for a new name. */
  readonly identity: EntryIdentity;
  /** The item as the dialog holds it, from when the person selected it (`holdEntries`): then it must also be what
   *  has the name now, on a FAT or an exFAT disk too. Let go of by then, the folder counts as gone. Left out, only
   *  `identity` is compared. */
  readonly held?: HeldItem;
}

export type PinResult =
  | { readonly kind: "pinned"; readonly choice: PinnedChoice }
  /** Items that are now another file, are gone, or are there where nothing was: their indexes. Nothing is held. To
   *  go on with what is there now, ask `identifyEntries` again and call once more. */
  | { readonly kind: "changed"; readonly items: readonly number[] }
  /** The disk stood still for 5 seconds, or this took 30 in all. */
  | { readonly kind: "noAnswer" }
  /** The folder is gone, is another one, or could not be opened. */
  | { readonly kind: "folderUnavailable" }
  /** Items that no app can be given: a link, a pipe, a device; where folders are chosen, Home as a whole, a hidden
   *  folder in it, and what is neither in Home nor on a disk that was put in. Their indexes. */
  | { readonly kind: "notAllowed"; readonly items: readonly number[] }
  /** Items to be opened that the person may not read: a file, or a folder whose names or content are closed to them.
   *  Never for a save. Their indexes. Nothing is held. */
  | { readonly kind: "notReadable"; readonly items: readonly number[] }
  /** A save: new names that the folder's disk does not take, as FAT, exFAT and NTFS do with `what?.txt`. Their
   *  indexes. Nothing is held. */
  | { readonly kind: "nameRefused"; readonly items: readonly number[] }
  /** A save over files on an NTFS disk that has too little room for it: saving there could lose the old file.
   *  Their indexes. Nothing is held. */
  | { readonly kind: "noRoom"; readonly items: readonly number[] }
  /** The same, where the disk did not say how much room it has: not to be told as safe. */
  | { readonly kind: "roomUnknown"; readonly items: readonly number[] }
  /** Another `pinChoice` or `releaseChoice` came after this one, or the signal was aborted. Nothing is held. It
   *  comes at once, whatever the disk does. */
  | { readonly kind: "superseded" };

declare const pinned: unique symbol;

/** The open folder and its items. The framework's: the app only passes it on, to the same request. */
export interface PinnedChoice {
  readonly [pinned]: true;
}

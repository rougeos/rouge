// The Trash in the dock (T2884): its controller. Nothing is wired yet: each account's Trash folder is the
// system's to make (T783) and Files has its part (T2885), so it is told of none and the dock draws none.
// The canvas gives it a made-up one. The dock learns whether the Trash has something in it, and at most
// how many items: never a name, nor where a file came from.
import { controller } from "@rouge-kit/react";

//
// Types.
//

export interface DockTrash {
  /** How it stood before, for the round's comparison: until the owner has said yes to the new place. */
  readonly isBefore?: boolean;
  /** It keeps its angle under a held file, with the plate alone: until the owner has chosen. */
  readonly isStillUnderFile?: boolean;
  readonly isFull: boolean;
  /** How many items are in it, where that is told. */
  readonly count: number | undefined;
  /** A file is held over it. */
  readonly isTarget: boolean;
}

export interface DockTrashController {
  /** Undefined while there is none to show. */
  readonly trash: DockTrash | undefined;
  readonly onOpenTrash: () => void;
  /** Files asks before it empties it. */
  readonly onEmptyTrash: () => void;
}

//
// Controller.
//

export const useDockTrash = controller(function useDockTrash(): DockTrashController {
  return { trash: undefined, onOpenTrash: () => {}, onEmptyTrash: () => {} };
});

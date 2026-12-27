// What the system menu needs to draw its rows, and what a chosen row does (T2200). For the design
// round: it offers nothing yet, and the canvas stands in for it.
import { controller } from "@rouge-kit/react";

//
// Types.
//

export type SessionEnd = "restart" | "shutDown" | "signOut";

export type SystemMenuRow = "about" | "settings" | "lock" | "sleep" | SessionEnd;

export interface SystemMenuController {
  /** The person's full name, or their account's name. */
  readonly personName: string;
  /** Whether the screen can be locked: a password can be checked. */
  readonly canLock: boolean;
  /** Which ends would be asked about first: unfinished work, or someone else signed in. */
  readonly asked: readonly SessionEnd[];
  readonly choose: (row: SystemMenuRow) => void;
}

//
// Controller.
//

export const useSystemMenu = controller(function useSystemMenu(): SystemMenuController {
  return { personName: "", canLock: false, asked: [], choose: () => undefined };
});

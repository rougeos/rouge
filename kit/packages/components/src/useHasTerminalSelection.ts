// Whether something is selected in a terminal, for what an app offers only then, as Copy
// (docs/terminal.md, "Selection").
import { controller } from "@rouge-kit/react";
import { useSyncExternalStore } from "react";
import type { TerminalHandle } from "./terminal-session.ts";

/** The component renders again when the answer changes, and not while a drag goes on over more of
 *  the text. */
export const useHasTerminalSelection = controller(function useHasTerminalSelection(terminal: TerminalHandle): boolean {
  return useSyncExternalStore(terminal.onSelectionChange, terminal.hasSelection);
});

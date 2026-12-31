// TerminalView: a terminal inside an app (docs/terminal.md). The app writes the session's output to
// the handle of `useTerminal`, sends on what the hook's `onInput` gives and sizes the session by
// `onResize`.
import { useEffect, useRef, type FC } from "react";
import { askCopy } from "@rouge-kit/react";
import { sessions } from "./useTerminal.ts";
import type { TerminalHandle, TerminalPaste, TerminalSize, Took } from "./terminal-session.ts";

//
// Props.
//

export interface TerminalViewProps {
  readonly terminal: TerminalHandle;
  /** For the screen reader. */
  readonly label: string;
  readonly testID?: string;
  /** In points: 13 without it, held within 9 to 24 (docs/terminal.md, "Text size"). For the design
   *  round of T507, not settled. */
  readonly textSize?: number;
  readonly onResize: (size: TerminalSize) => Promise<Took>;
  /** More input than is held: none of it is sent. */
  readonly onInputRefused: () => void;
  /** A link that the program printed was pressed with the shortcut key. The app decides what opens. */
  readonly onOpenLink: (url: string) => void;
  /** A paste with a line break, for a program that did not ask for marked pastes: each line would
   *  run at once. Nothing is sent unless this resolves true (docs/terminal.md, "Paste"). */
  readonly onConfirmPaste: (paste: TerminalPaste) => Promise<boolean>;
}

//
// Component.
//

export const TerminalView: FC<TerminalViewProps> = props => {
  const { terminal, label, testID, textSize, onResize, onInputRefused, onOpenLink, onConfirmPaste } = props;
  const session = sessions.get(terminal)!;
  const listeners = useRef({ onResize, onInputRefused, onOpenLink, onConfirmPaste });
  listeners.current = { onResize, onInputRefused, onOpenLink, onConfirmPaste };

  useEffect(() => session.attach(() => ({ ...listeners.current, onCopy: text => void askCopy(text) })), [session]);

  // It takes the focus by itself, and shows it by its cursor: filled with the keyboard, an outline without.
  return <terminal source={session.source} textSize={textSize} aria-label={label} testID={testID} style={{ w: "full", h: "full" }} />;
};

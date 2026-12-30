// TerminalView: a terminal inside an app (docs/terminal.md). The app writes the session's output to
// the handle of `useTerminal` and sends on what `onInput` and `onResize` give.
import { useEffect, useRef, type FC } from "react";
import { askCopy } from "@rouge-kit/react";
import { sessions } from "./useTerminal.ts";
import type { TerminalHandle, TerminalSize, Took } from "./terminal-session.ts";

//
// Props.
//

export interface TerminalViewProps {
  readonly terminal: TerminalHandle;
  /** For the screen reader. */
  readonly label: string;
  readonly testID?: string;
  /** The bytes to send, as they are. One call is out at a time. */
  readonly onInput: (bytes: Uint8Array) => Promise<Took>;
  readonly onResize: (size: TerminalSize) => Promise<Took>;
  /** More input than is held: none of it is sent. */
  readonly onInputRefused: () => void;
  readonly onTitleChange: (title: string) => void;
  readonly onBell: () => void;
  /** A link that the program printed was pressed with the shortcut key. The app decides what opens. */
  readonly onOpenLink: (url: string) => void;
}

//
// Component.
//

export const TerminalView: FC<TerminalViewProps> = props => {
  const { terminal, label, testID, onInput, onResize, onInputRefused, onTitleChange, onBell, onOpenLink } = props;
  const session = sessions.get(terminal)!;
  const listeners = useRef({ onInput, onResize, onInputRefused, onTitleChange, onBell, onOpenLink });
  listeners.current = { onInput, onResize, onInputRefused, onTitleChange, onBell, onOpenLink };

  useEffect(() => session.attach(() => ({ ...listeners.current, onCopy: text => void askCopy(text) })), [session]);

  // It takes the focus by itself, and shows it by its cursor: filled with the keyboard, an outline without.
  return <terminal source={session.source} aria-label={label} testID={testID} style={{ w: "full", h: "full" }} />;
};

// The handle of one terminal: what an app writes to and resets. The terminal lasts as long as the
// component of this hook, with or without a TerminalView (docs/terminal.md).
import { useEffect, useRef, useState } from "react";
import { loadHost } from "@rouge-kit/react/platform";
import { makeTerminalSession, type TerminalHandle, type TerminalHost, type TerminalListeners, type TerminalSession } from "./terminal-session.ts";

let next = 1;

/** A handle's own session, which the view reads: nothing an app sees. */
export const sessions = new WeakMap<TerminalHandle, TerminalSession>();

/** `listeners` are the terminal's: they are told with a view and without, and may be new ones at
 *  each render. */
export function useTerminal(listeners: TerminalListeners): TerminalHandle {
  const latest = useRef(listeners);
  latest.current = listeners;
  const [session] = useState(() => {
    const made = makeTerminalSession(() => loadHost() as unknown as TerminalHost, `terminal-${process.pid}-${next++}`, () => latest.current);
    sessions.set(made.handle, made);
    return made;
  });
  useEffect(() => session.hold(), [session]);
  return session.handle;
}

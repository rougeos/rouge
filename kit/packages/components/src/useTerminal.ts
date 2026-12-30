// The handle of one terminal: what an app writes to and resets. The terminal lasts as long as the
// component of this hook, with or without a TerminalView (docs/terminal.md).
import { useEffect, useState } from "react";
import { loadHost } from "@rouge-kit/react/platform";
import { makeTerminalSession, type TerminalHandle, type TerminalHost, type TerminalSession } from "./terminal-session.ts";

let next = 1;

/** A handle's own session, which the view reads: nothing an app sees. */
export const sessions = new WeakMap<TerminalHandle, TerminalSession>();

export function useTerminal(): TerminalHandle {
  const [session] = useState(() => {
    const made = makeTerminalSession(() => loadHost() as unknown as TerminalHost, `terminal-${process.pid}-${next++}`);
    sessions.set(made.handle, made);
    return made;
  });
  useEffect(() => session.hold(), [session]);
  return session.handle;
}

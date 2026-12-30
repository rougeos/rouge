// The handle of one TerminalView: what an app writes to and resets (docs/terminal.md).
import { useState } from "react";
import { loadHost } from "@rouge-kit/react/platform";
import { makeTerminalSession, type TerminalHandle, type TerminalHost, type TerminalSession } from "./terminal-session.ts";

let next = 1;

/** A handle's own session, which the view reads: nothing an app sees. */
export const sessions = new WeakMap<TerminalHandle, TerminalSession>();

export function useTerminal(): TerminalHandle {
  const [handle] = useState(() => {
    const session = makeTerminalSession(() => loadHost() as unknown as TerminalHost, `terminal-${process.pid}-${next++}`);
    sessions.set(session.handle, session);
    return session.handle;
  });
  return handle;
}

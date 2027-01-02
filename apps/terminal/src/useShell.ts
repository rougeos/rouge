import { useCallback, useLayoutEffect, useRef, useState } from "react";
import { useTerminal, type TerminalViewProps } from "@rouge-kit/components";
import { controller, onClosing } from "@rouge-kit/react";
import type { connectTerminal, Session, TerminalConnection } from "./sessions.ts";

export interface ShellData extends Pick<TerminalViewProps, "terminal" | "onResize"> {
  readonly status: "ended" | "lost" | "missing" | "refused" | undefined;
  /** The history is drawn and the shell takes input. */
  readonly isLive: boolean;
  /** A command runs, or an agent works: not one that waits for the person. Nothing says it yet (T3161). */
  readonly isActive?: boolean;
}

export const useShell = controller(function useShell(
  pair: Session, connect: typeof connectTerminal | undefined,
): ShellData {
  const connection = useRef<TerminalConnection | undefined>(undefined);
  const terminal = useTerminal({
    onInput: async bytes => connection.current?.onInput(bytes) ?? "over",
    onTitleChange: () => {},
    onBell: () => {},
  });
  const [status, setStatus] = useState<ShellData["status"]>();
  const [isLive, setIsLive] = useState(false);

  useLayoutEffect(() => {
    if (!connect) {
      return;
    }
    const lifetime = new AbortController();
    let client: TerminalConnection | undefined;
    const close = () => {
      if (!client) {
        lifetime.abort();
      } else if (connection.current === client) {
        connection.current = undefined;
        return client.detach().catch(() => lifetime.abort());
      }
    };
    const stop = onClosing(close);
    // Only the visible tab has a view. A restored tab waits until its
    // first visit, then keeps reading even while another tab is in front.
    void terminal.measured(lifetime.signal).then(async size => {
      if (!size || lifetime.signal.aborted) {
        return;
      }
      client = connect(pair, terminal, size, lifetime.signal, () => {}, setIsLive);
      connection.current = client;
      const end = await client.finished;
      if (connection.current !== client) {
        return;
      }
      connection.current = undefined;
      if (end.kind === "ended" || end.kind === "recorded") {
        setStatus("ended");
      } else if (end.kind === "missingEnvironment" || (end.kind === "failed" && end.parameters.reason === "no_environment")) {
        setStatus("missing");
      } else if (end.kind === "failed") {
        setStatus("refused");
      } else if (end.kind !== "detached") {
        setStatus("lost");
      }
    }).catch(() => {
      if (!lifetime.signal.aborted && connection.current === client) {
        connection.current = undefined;
        setStatus("lost");
      }
    });
    return () => {
      stop();
      void close();
    };
  }, [pair, terminal, connect]);

  return {
    status,
    isLive: isLive && !status,
    terminal,
    onResize: useCallback<ShellData["onResize"]>(async size => connection.current?.onResize(size) ?? "over", []),
  };
});

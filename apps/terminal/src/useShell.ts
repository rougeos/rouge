import { useCallback, useEffect, useRef, useState } from "react";
import { useTerminal, type TerminalViewProps } from "@rouge-kit/components";
import { controller, onClosing } from "@rouge-kit/react";
import type { connectTerminal, Session, TerminalConnection } from "./sessions.ts";

export interface ShellData extends Pick<TerminalViewProps, "terminal" | "onResize"> {
  readonly status: "ended" | "lost" | "missing" | "refused" | undefined;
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

  useEffect(() => {
    if (!connect) {
      return;
    }
    const lifetime = new AbortController();
    const client = connect(pair, terminal, { rows: 24, columns: 80 }, lifetime.signal, () => {});
    connection.current = client;
    const close = () => {
      if (connection.current !== client) {
        return;
      }
      connection.current = undefined;
      return client.detach().catch(() => lifetime.abort());
    };
    const stop = onClosing(close);
    void client.finished.then(end => {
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
    }, () => {
      if (connection.current === client) {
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
    terminal,
    onResize: useCallback<ShellData["onResize"]>(async size => connection.current?.onResize(size) ?? "over", []),
  };
});

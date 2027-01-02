// One mounted hook per attached pair, independent of the selected tab and SplitView tree (T2819).
import { useLayoutEffect, type FC } from "react";
import { useHasTerminalSelection } from "@rouge-kit/components";
import type { connectTerminal, Session } from "./sessions.ts";
import { useIsBusy } from "./useIsBusy.ts";
import { useShell, type ShellData } from "./useShell.ts";

//
// Types.
//

export interface OpenShell extends ShellData {
  readonly hasSelection: boolean;
  readonly isBusy: boolean;
}

//
// Props.
//

interface ConnectionProps {
  readonly pair: Session;
  readonly connect: typeof connectTerminal | undefined;
  readonly onChange: (pair: Session, shell: OpenShell | undefined) => void;
}

//
// Component.
//

export const Connection: FC<ConnectionProps> = props => {
  const { pair, connect, onChange } = props;
  const { status, isLive, isActive, terminal, onResize } = useShell(pair, connect);
  const isBusy = useIsBusy(!!isActive && !status);
  const hasSelection = useHasTerminalSelection(terminal);
  useLayoutEffect(() => {
    onChange(pair, { status, isLive, isBusy, hasSelection, terminal, onResize });
    return () => onChange(pair, undefined);
  }, [pair, status, isLive, isBusy, hasSelection, terminal, onResize, onChange]);
  return undefined;
};

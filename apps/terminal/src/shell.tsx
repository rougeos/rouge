import { useLayoutEffect, useRef, useState, type FC } from "react";
import { Button, Column, TerminalView } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { ShellData } from "./useShell.ts";

//
// Props.
//

interface ShellProps {
  readonly shell: ShellData;
  readonly environment: string;
  readonly testID: string;
  readonly textSize: number;
  readonly isInactive?: boolean;
  readonly onRefresh?: () => void;
}

//
// Style.
//

const Screen = tiwi(Column)`
  flex-1
  min-h-0

  ${{
    inactive: "opacity-80",
  }}
`;

const Notice = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
  px-3
  py-2
`;

//
// Component.
//

export const Shell: FC<ShellProps> = props => {
  const { shell, environment, testID, textSize, isInactive, onRefresh } = props;
  const { status, terminal, onResize } = shell;
  const [isRefused, setIsRefused] = useState(false);
  const area = useRef<HostNode>(null);
  const shouldFocus = !isInactive && !!onRefresh;
  useLayoutEffect(() => {
    if (shouldFocus && area.current) {
      void native.focusFirst(area);
    }
  }, [terminal, shouldFocus]);
  const message = status === "ended" ? t`This shell ended.`
    : status === "missing" ? t`This environment is no longer available.`
    : status === "refused" ? t`Couldn’t open this session.`
    : status === "lost" ? t`Connection lost. Refresh to check whether the shell is still running.`
    : isRefused ? t`Terminal couldn’t send that input. Try a smaller amount.` : undefined;

  return (
    <>
      <Screen ref={area} role="none" $inactive={isInactive}>
        <TerminalView terminal={terminal} label={t.string`Shell in ${environment}`} testID={testID} textSize={textSize}
          onResize={onResize} onInputRefused={() => setIsRefused(true)} onOpenLink={() => {}}
          onConfirmPaste={async () => false} />
      </Screen>
      {message && <Notice role="status" testID={`${testID}-error`}>{message}</Notice>}
      {status && onRefresh && <Button testID={`${testID}-refresh`} onPress={onRefresh}><Tr>Refresh Sessions</Tr></Button>}
    </>
  );
};

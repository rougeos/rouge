import { useLayoutEffect, useRef, useState, type FC } from "react";
import { Button, Column, TerminalView, type TerminalPaste } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { PasteDialog } from "./pasteDialog.tsx";
import type { ShellData } from "./useShell.ts";

//
// Props.
//

interface ShellProps {
  readonly shell: ShellData;
  readonly environment: string;
  readonly testID: string;
  readonly textSize: number;
  /** Each new number asks the pane in use to take the keyboard back. */
  readonly focusRequest: number;
  readonly isInactive?: boolean;
  /** The keyboard is in use beside the shells: a shell that comes to the front does not take it. */
  readonly isKeyboardElsewhere?: boolean;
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
  const { shell, environment, testID, textSize, focusRequest, isInactive, isKeyboardElsewhere, onRefresh } = props;
  const { status, terminal, onResize } = shell;
  const [isRefused, setIsRefused] = useState(false);
  const [paste, setPaste] = useState<{ lines: number; answer: (shouldPaste: boolean) => void }>();
  const cancelPaste = useRef<(() => void) | undefined>(undefined);
  const area = useRef<HostNode>(null);
  const shouldFocus = !isInactive && !isKeyboardElsewhere && !!onRefresh;
  useLayoutEffect(() => {
    if (shouldFocus && area.current) {
      void native.focusFirst(area);
    }
  }, [terminal, shouldFocus, focusRequest]);
  // A hidden tab keeps its terminal alive. The question belongs to this pane only.
  useLayoutEffect(() => () => cancelPaste.current?.(), [terminal, status, isInactive]);

  function confirmPaste({ lines, signal }: TerminalPaste): Promise<boolean> {
    if (status || isInactive || signal.aborted || cancelPaste.current) {
      return Promise.resolve(false);
    }
    return new Promise(resolve => {
      const answer = (shouldPaste: boolean) => {
        if (cancelPaste.current !== cancel) {
          return;
        }
        cancelPaste.current = undefined;
        signal.removeEventListener("abort", cancel);
        setPaste(undefined);
        resolve(shouldPaste);
      };
      const cancel = () => answer(false);
      cancelPaste.current = cancel;
      signal.addEventListener("abort", cancel);
      setPaste({ lines, answer });
    });
  }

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
          onConfirmPaste={confirmPaste} />
      </Screen>
      {paste && <PasteDialog lines={paste.lines} onAnswer={paste.answer} />}
      {message && <Notice role="status" testID={`${testID}-error`}>{message}</Notice>}
      {status && onRefresh && <Button testID={`${testID}-refresh`} onPress={onRefresh}><Tr>Refresh Sessions</Tr></Button>}
    </>
  );
};

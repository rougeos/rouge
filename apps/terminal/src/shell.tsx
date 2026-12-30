import { useState, type FC } from "react";
import { Column, TerminalView, useTerminal } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { connectTerminal, Session } from "./sessions.ts";
import { useShell } from "./useShell.ts";

//
// Props.
//

interface ShellProps {
  readonly pair: Session;
  readonly environment: string;
  readonly connect?: typeof connectTerminal;
}

//
// Style.
//

const Screen = tiwi(Column)`
  flex-1
  min-h-0
  p-3
`;

const Notice = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
  px-3
  pb-2
`;

//
// Component.
//

export const Shell: FC<ShellProps> = props => {
  const { pair, environment, connect } = props;
  const terminal = useTerminal();
  const { status, onInput, onResize } = useShell(pair, terminal, connect);
  const [isRefused, setIsRefused] = useState(false);
  const message = status === "ended" ? t`This session ended. Choose Sessions to open another.`
    : status === "missing" ? t`This environment is no longer available.`
    : status === "refused" ? t`Couldn’t open this session. Choose Sessions to see what’s running.`
    : status === "lost" ? t`Connection lost. Check Sessions to see if the shell is still running.`
    : isRefused ? t`Terminal couldn’t send that input. Try a smaller amount.` : undefined;

  return (
    <>
      <Screen role="none">
        <TerminalView terminal={terminal} label={t.string`Shell in ${environment}`} testID="terminal-screen"
          onInput={onInput} onResize={onResize} onInputRefused={() => setIsRefused(true)}
          onTitleChange={() => {}} onBell={() => {}} onOpenLink={() => {}} />
      </Screen>
      {message && <Notice role="status">{message}</Notice>}
    </>
  );
};

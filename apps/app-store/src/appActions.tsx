import { useEffect, useState, type FC } from "react";
import { Column, Icon, ProgressBar, Row } from "@rouge-kit/components";
import { triangleAlert } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { SettledButton } from "./settledButton.tsx";
import type { Action, Stage, State } from "./useMarket.ts";

//
// Props.
//

interface AppActionsProps {
  readonly name: string;
  readonly isSystem: boolean;
  readonly state: State | undefined;
  readonly stage: Stage | undefined;
  /** Of the download, while it runs. */
  readonly percent: number | undefined;
  readonly hasFailed: boolean;
  readonly isOffline: boolean;
  readonly onChange: (action: Action) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  items-end
  gap-controls
  shrink-0
`;

const Buttons = tiwi(Row)`
  items-center
  gap-controls
`;

const Progress = tiwi(Column)`
  w-[200px]
  gap-1.5
`;

const Line = tiwi(Row)`
  justify-between
  gap-controls
`;

const Words = tiwi.text`
  text-xs
  text-primary
`;

const Share = tiwi.text`
  text-xs
  text-secondary
  tabular-nums
`;

const Failure = tiwi(Row)`
  items-center
  gap-icon
  text-danger
`;

const Problem = tiwi.text`
  text-xs
  text-danger
`;

const Note = tiwi.text`
  max-w-[200px]
  text-xs
  text-secondary
  text-end
  whitespace-normal
`;

//
// Component.
//

/** How long the sample takes to open an app. */
const OPENING_MS = 1200;

/** What can be done with the app now: one main button, always in the same place, and under it what is
 *  rarely wanted (T3034, T3094). */
export const AppActions: FC<AppActionsProps> = props => {
  const { name, isSystem, state, stage, percent, hasFailed, isOffline, onChange } = props;
  const [isOpening, setOpening] = useState(false);
  const [hasWorked, setWorked] = useState(false);
  if (stage && !hasWorked) {
    setWorked(true);
  }

  useEffect(() => {
    if (!isOpening) {
      return undefined;
    }
    const timer = setTimeout(() => setOpening(false), OPENING_MS);
    return () => clearTimeout(timer);
  }, [isOpening]);

  if (stage) {
    const words = stage === "removing" ? t`Removing…`
      : stage === "installing" ? t`Installing…`
      : stage === "downloading" ? t`Downloading…`
      : stage === "preparing" ? t`Preparing…` : t`Waiting…`;
    return (
      <Layout>
        <Progress>
          <Line>
            <Words role="status">{words}</Words>
            {percent !== undefined && <Share>{t`${percent}%`}</Share>}
          </Line>
          <ProgressBar label={words} value={percent === undefined ? undefined : percent / 100} testID="app-progress" />
        </Progress>
        {stage !== "installing" && stage !== "removing" && (
          <SettledButton isInPlaceOfAnother size="large" isPill testID="app-cancel" onPress={() => onChange("cancel")}><Tr>Cancel</Tr></SettledButton>
        )}
      </Layout>
    );
  }
  if (isSystem) {
    return <Layout><Note><Tr>Comes with the system</Tr></Note></Layout>;
  }
  if (state === "blocked") {
    return <Layout><Note role="status"><Tr>Can’t be installed. Its signature isn’t valid.</Tr></Note></Layout>;
  }
  const isInstalled = state === "installed" || state === "new" || state === "ready";
  const canFetch = !isInstalled || state === "new";
  return (
    <Layout role="group" aria-label={t`Manage ${name}`}>
      <Buttons>
        {canFetch && (
          <SettledButton variant="primary" size="large" isPill isInPlaceOfAnother={hasWorked} isDisabled={isOffline}
            testID={isInstalled ? "app-update" : "app-install"} onPress={() => onChange("start")}>
            {hasFailed ? <Tr>Try Again</Tr> : isInstalled ? <Tr>Update</Tr> : <Tr>Install</Tr>}
          </SettledButton>
        )}
        {isInstalled && (
          <SettledButton variant={canFetch ? "base" : "primary"} size="large" isPill isInPlaceOfAnother={hasWorked}
            isDisabled={isOpening} testID="app-open" onPress={() => setOpening(true)}><Tr>Open</Tr></SettledButton>
        )}
      </Buttons>
      {/* Beside Remove and not under it: what is said here moves nothing on the page. */}
      <Buttons>
        {state === "ready" && <Note role="status"><Tr>Reopen it to use the update.</Tr></Note>}
        {canFetch && isOffline && <Note role="status"><Tr>You’re offline.</Tr></Note>}
        {canFetch && hasFailed && !isOffline && (
          <Failure role="status">
            <Icon icon={triangleAlert} size={14} />
            <Problem>{isInstalled ? <Tr>Couldn’t update this app.</Tr> : <Tr>Couldn’t install this app.</Tr>}</Problem>
          </Failure>
        )}
        {isInstalled && (
          <SettledButton size="large" isPill isInPlaceOfAnother={hasWorked} testID="app-remove"
            onPress={() => onChange("remove")}><Tr>Remove…</Tr></SettledButton>
        )}
      </Buttons>
    </Layout>
  );
};

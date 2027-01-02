// Where the system's updates stand, as one row (T3233): the state in words, one line under it, and
// at the end the one action it calls for, with the download's bar beside it. Every state is the same
// row, so that nothing below it moves when one turns into the next.
import type { FC, ReactNode } from "react";
import { formatDate, formatSize, formatTime, t, Tr, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Button, ProgressBar, Row, SectionRow, Spinner, Tooltip } from "@rouge-kit/components";
import { AreaTile } from "./areaTile.tsx";
import { updateGlyph } from "./glyphs.ts";
import { useSystem } from "./useSystem.ts";
import { useUpdates, type Ending } from "./useUpdates.ts";

//
// Props.
//

interface UpdateStatusRowProps {
  readonly testID: string;
}

//
// Style.
//

const Controls = tiwi(Row)`
  shrink-0
  items-center
  gap-controls
`;

const Bar = tiwi.view`
  w-[120px]
`;

//
// Component.
//

export const UpdateStatusRow: FC<UpdateStatusRowProps> = props => {
  const { testID } = props;
  const { version, newVersion, newDate, totalBytes, phase, onCheck, onDownload, onStop, onRestart, onInstallAgain } = useUpdates();
  const { isAdministrator } = useSystem();

  const row = (headline: Text, detail: Text, end: ReactNode, isWarning?: boolean) => (
    <SectionRow label={headline} detail={detail} picture={<AreaTile icon={updateGlyph} hue="cyan" size="large" />} isWarning={isWarning} isStatus testID={testID}>
      {end}
    </SectionRow>
  );
  const check = (
    <Button testID={`${testID}-check`} onPress={onCheck}><Tr>Check Now</Tr></Button>
  );

  switch (phase.kind) {
    case "idle": {
      if (phase.checkedAt === undefined) {
        return row(t`Version ${version}`, t`Not checked for updates yet`, check);
      }
      const time = formatTime(phase.checkedAt);
      return row(t`Version ${version} is up to date`, t`Checked today at ${time}`, check);
    }
    case "checking":
      return row(t`Checking for updates…`, t`This computer has version ${version}`, (
        <Controls role="none">
          <Spinner size={16} isImmediate label={t`Checking for updates`} />
          <Button isDisabled testID={`${testID}-check`}><Tr>Check Now</Tr></Button>
        </Controls>
      ));
    case "available": {
      if (phase.missingBytes !== undefined) {
        const missing = formatSize(phase.missingBytes);
        return row(t`Version ${newVersion} is available`, t`Not enough space. Free up ${missing} to download it.`,
          <Button testID={`${testID}-storage`}><Tr>Open Storage</Tr></Button>, true);
      }
      const date = formatDate(newDate, { month: "long", day: "numeric" });
      const size = formatSize(totalBytes);
      return row(t`Version ${newVersion} is available`, t`${date}. At most ${size} to download.`,
        <Button testID={`${testID}-download`} onPress={onDownload}><Tr>Download</Tr></Button>);
    }
    case "downloading": {
      const done = phase.doneBytes === undefined ? undefined : formatSize(phase.doneBytes);
      const size = formatSize(totalBytes);
      return row(t`Downloading version ${newVersion}`, done === undefined ? t`Starting…` : t`${done} of ${size}`, (
        <Controls role="none">
          <Bar role="none">
            <ProgressBar label={t`Downloading version ${newVersion}`} value={phase.doneBytes === undefined ? undefined : phase.doneBytes / totalBytes} testID={`${testID}-progress`} />
          </Bar>
          <Button testID={`${testID}-stop`} onPress={onStop}><Tr>Stop</Tr></Button>
        </Controls>
      ));
    }
    case "preparing":
      return row(t`Preparing version ${newVersion}`, t`This part can’t be stopped.`, (
        <Controls role="none">
          <Bar role="none">
            <ProgressBar label={t`Preparing version ${newVersion}`} value={undefined} testID={`${testID}-progress`} />
          </Bar>
          <Button isDisabled testID={`${testID}-stop`}><Tr>Stop</Tr></Button>
        </Controls>
      ));
    case "ready":
      return row(t`Version ${newVersion} is ready`, t`It starts when you restart. Your windows come back.`,
        <Button testID={`${testID}-restart`} onPress={onRestart}><Tr>Restart…</Tr></Button>);
    case "goingBack":
      return row(t`Restart to finish going back`, t`Your windows come back.`,
        <Button testID={`${testID}-restart`} onPress={onRestart}><Tr>Restart…</Tr></Button>);
    case "ended": {
      const missing = formatSize(phase.missingBytes ?? 0);
      const sentences: Record<Ending, Text> = {
        stopped: t`Nothing changed. You can download it again at any time.`,
        turnedOff: t`The computer was turned off meanwhile. Nothing changed.`,
        noConnection: t`Can’t reach the server. Check your internet connection.`,
        noRoom: t`Not enough space. Free up ${missing}, then try again.`,
        notVerified: t`We couldn’t confirm it came from us. Try again later.`,
        oldSignature: t`Its signature is no longer trusted. Check again later.`,
        earlierMissing: t`An earlier update it needs isn’t available. Try later.`,
        justStarted: t`The computer has only just started. Try in a minute.`,
        unknown: t`Something went wrong. Try again later.`,
      };
      const isCheck = phase.task === "check";
      const headline = isCheck ? t`Couldn’t check for updates`
        : phase.ending === "stopped" ? t`Download stopped` : t`Version ${newVersion} was not downloaded`;
      // A signature that is not trusted stays so: what may help is a newer publication.
      return row(headline, sentences[phase.ending], isCheck || phase.ending === "oldSignature" ? check : (
        <Button testID={`${testID}-download`} onPress={onDownload}>{phase.ending === "stopped" ? <Tr>Download</Tr> : <Tr>Try Again</Tr>}</Button>
      ));
    }
    case "setAside": {
      const detail = phase.because === "wentBack"
        ? t`This computer went back from it. The problem may return.`
        : t`It didn’t start, so this computer went back to ${version}.`;
      return row(t`Version ${newVersion} was set aside`, detail, isAdministrator ? (
        <Button testID={`${testID}-again`} onPress={onInstallAgain}><Tr>Install Again</Tr></Button>
      ) : (
        <Tooltip label={t`Only an administrator can install it again.`} testID={`${testID}-why`}>
          <Button isDisabled testID={`${testID}-again`}><Tr>Install Again</Tr></Button>
        </Tooltip>
      ), true);
    }
    case "broken":
      return row(t`Updates are not available`, t`The updater is damaged, so nothing can be changed here.`,
        <Button isDisabled testID={`${testID}-check`}><Tr>Check Now</Tr></Button>, true);
  }
};

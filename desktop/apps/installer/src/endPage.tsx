// How it ended, and what to do next.
import type { FC } from "react";
import { Button, Text } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { InstallState } from "@rouge-kit/system/installer";
import { InstallerPage } from "./installerPage.tsx";
import { keysWords, noteWords } from "./noteWords.ts";

//
// Props.
//

interface EndPageProps {
  readonly state: InstallState;
  readonly onRestart: (target: "system" | "firmware_settings") => void;
}

//
// Style.
//

const Line = tiwi.text`
  whitespace-normal
  text-primary
`;

//
// Component.
//

export const EndPage: FC<EndPageProps> = props => {
  const { state: ended, onRestart } = props;
  const { state, note, isDiskUntouched, shouldStartWindows, keys, keysNote } = ended;
  const isInstalled = state === "installed";
  const takeOut = isInstalled ? t`Take the stick out, then restart.` : undefined;
  const why = note ? noteWords(note) : undefined;
  const aboutKeys = keys === undefined ? undefined : keys === "protected" ? t`This computer's start-up keys are set.` : keysWords(keysNote);
  const aboutDisk = state !== "failed" ? undefined : isDiskUntouched ? t`Nothing on the disk was changed.` : t`The disk was already being changed: what was on it may be lost.`;
  const aboutWindows = shouldStartWindows
    ? t`Start Windows once, and look that the protection is on for every drive (manage-bde -status). Choose Windows in the computer's own start menu, often with F12, F11, F9 or Esc right after switching on.`
    : undefined;
  const lines = [takeOut, why, aboutKeys, aboutDisk, aboutWindows].filter(words => words !== undefined);

  return (
    <InstallerPage
      testID={isInstalled ? "installer-installed" : "installer-failed"}
      title={isInstalled ? t`Rouge is installed` : state === "failed" ? t`Rouge was not installed` : t`How it ended is not known`}
      said={lines}
      buttons={(
        <>
          <Button testID="installer-firmware" onPress={() => onRestart("firmware_settings")}><Tr>Restart into the computer's settings</Tr></Button>
          <Button isDefault testID="installer-restart" onPress={() => onRestart("system")}><Tr>Restart</Tr></Button>
        </>
      )}
    >
      {lines.map((words, place) => <Line key={place}>{words}</Line>)}
    </InstallerPage>
  );
};

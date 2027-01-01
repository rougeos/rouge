// The last question, on the disk that it names. Return alone never erases: neither button is the default,
// and none has the keys as the page comes.
import { useState, type FC } from "react";
import { Button, Checkbox, Text } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { InstallPlan } from "@rouge-kit/system/installer";
import { diskHolds, diskName } from "./diskWords.ts";
import { InstallerPage } from "./installerPage.tsx";
import { noteWords, warningWords } from "./noteWords.ts";

//
// Props.
//

interface ConfirmPageProps {
  readonly plan: InstallPlan;
  readonly isStarting: boolean;
  readonly onBack: () => void;
  readonly onStart: () => void;
}

//
// Style.
//

const Line = tiwi.text`
  whitespace-normal
  text-primary
`;

const Detail = tiwi.text`
  whitespace-normal
  text-secondary
`;

//
// Component.
//

export const ConfirmPage: FC<ConfirmPageProps> = props => {
  const { plan, isStarting, onBack, onStart } = props;
  const { disk } = plan;
  const [isAgreed, setIsAgreed] = useState(false);
  const isShared = disk.verdict === "erase_shared";
  const name = diskName(disk);
  const holds = diskHolds(disk);
  const lines = [
    t`Everything on this disk will be deleted. This cannot be undone.`,
    ...(disk.note ? [noteWords(disk.note)] : []),
    ...(plan.willSetKeys ? [t`This computer's start-up keys will be set too. It then starts only software that it trusts, Rouge among it. You can change that later in the computer's own settings.`] : []),
    ...(plan.isSecureBootOff ? [t`This computer trusts Rouge already, but Secure Boot is switched off. Switch it on in the computer's own settings to protect how it starts.`] : []),
    ...plan.warnings.map(warningWords),
  ];

  return (
    <InstallerPage
      testID="installer-confirm"
      title={t`Erase this disk?`}
      said={[name, ...holds, ...lines]}
      buttons={(
        <>
          <Button isCancel isDisabled={isStarting} testID="installer-back" onPress={onBack}><Tr>Go Back</Tr></Button>
          <Button isDestructive isDisabled={isStarting || (isShared && !isAgreed)} testID="installer-erase" onPress={onStart}><Tr>Erase and Install</Tr></Button>
        </>
      )}
    >
      <Line>{name}</Line>
      {holds.map((words, place) => <Detail key={place}>{words}</Detail>)}
      {lines.map((words, place) => <Line key={place}>{words}</Line>)}
      {isShared ? <Checkbox isChecked={isAgreed} testID="installer-agree" onChange={setIsAgreed}>{t`Erase it, although other disks can lose data`}</Checkbox> : undefined}
    </InstallerPage>
  );
};

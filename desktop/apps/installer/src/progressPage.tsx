// How far the installation is. There is no way back from here, so there is no button.
import type { FC } from "react";
import { ProgressBar, Text } from "@rouge-kit/components";
import { t, type Text as Words } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { InstallState, InstallStep } from "@rouge-kit/system/installer";
import { InstallerPage } from "./installerPage.tsx";

//
// Constants.
//

const stepWords = (step: InstallStep | undefined): Words => {
  switch (step) {
    case "checking": return t`Checking this stick`;
    case "erasing": return t`Erasing the disk`;
    case "formatting": return t`Preparing the disk`;
    case "copying": return t`Copying Rouge`;
    case "installing": return t`Installing Rouge`;
    case "verifying": return t`Checking what was installed`;
    case "finishing": return t`Finishing`;
    default: return t`Working`;
  }
};

//
// Props.
//

interface ProgressPageProps {
  readonly state: InstallState;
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

export const ProgressPage: FC<ProgressPageProps> = props => {
  const { state } = props;
  const { step, percent } = state;
  const words = stepWords(step);
  const warning = t`Do not switch the computer off or take the stick out.`;

  return (
    <InstallerPage testID="installer-progress" title={t`Installing Rouge`} said={[warning]}>
      <Line role="status">{words}</Line>
      <ProgressBar label={words} value={percent === undefined ? undefined : percent / 100} testID="installer-bar" />
      <Line>{warning}</Line>
    </InstallerPage>
  );
};

// Going back to the version before (T3233): the row that offers it, and, once pressed, says that it
// waits for the restart and takes it back. Only an administrator may (as advised; the owner's
// question is open).
import type { FC } from "react";
import { t, Tr } from "@rouge-kit/intl";
import { Button, SectionRow, Tooltip } from "@rouge-kit/components";
import { useSystem } from "./useSystem.ts";
import { useUpdates } from "./useUpdates.ts";

//
// Props.
//

interface GoBackRowProps {
  readonly testID: string;
}

//
// Component.
//

export const GoBackRow: FC<GoBackRowProps> = props => {
  const { testID } = props;
  const { version, previousVersion, phase, onGoBack, onStay } = useUpdates();
  const { isAdministrator } = useSystem();

  if (phase.kind === "broken") {
    return (
      <SectionRow label={t`Go Back`} detail={t`Not available now.`} testID={testID}>
        <Button isDisabled testID={`${testID}-button`}><Tr>Go Back</Tr></Button>
      </SectionRow>
    );
  }
  const isGoingBack = phase.kind === "goingBack";
  const isBusy = phase.kind === "checking" || phase.kind === "downloading" || phase.kind === "preparing";
  const button = (
    <Button isDisabled={!isAdministrator || isBusy} testID={`${testID}-button`} onPress={isGoingBack ? onStay : onGoBack}>
      {isGoingBack ? <Tr>Keep Version {version}</Tr> : <Tr>Go Back</Tr>}
    </Button>
  );

  return (
    <SectionRow
      label={isGoingBack ? t`Going back to version ${previousVersion}` : t`Go Back to Version ${previousVersion}`}
      detail={isGoingBack ? t`Until you restart, you can change your mind.` : t`Your files, apps and settings are kept.`}
      testID={testID}
    >
      {isAdministrator ? button : <Tooltip label={t`Only an administrator can go back.`} testID={`${testID}-why`}>{button}</Tooltip>}
    </SectionRow>
  );
};

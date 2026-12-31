// The dialog of an app that closed before it showed a window: the library's dialog with one sentence
// that names it, "Close" and "Try Again". Return is "Try Again", Escape is "Close".
import type { FC } from "react";
import { Dialog } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import type { StartFailQuestion } from "./useStartFailQuestion.ts";

//
// Props.
//

interface StartFailDialogProps {
  readonly question: StartFailQuestion;
  readonly onTryAgain: () => void;
  readonly onClose: () => void;
}

//
// Component.
//

export const StartFailDialog: FC<StartFailDialogProps> = props => {
  const { question, onTryAgain, onClose } = props;
  const { appName } = question;

  return (
    <Dialog title={t`This App Couldn’t Open`} description={t`“${appName}” closed before showing a window.`} confirmLabel={t`Try Again`} cancelLabel={t`Close`}
      hasOwnSurface isUnasked testID="start-failed" onConfirm={onTryAgain} onCancel={onClose} />
  );
};

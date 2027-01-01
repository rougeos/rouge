// The message on a window whose app does not answer (T662, T2857), as the owner approved it: the
// library's dialog. Nobody asked to lose anything, so no button is the default: "Wait" is Escape, and
// Return does nothing.
import type { FC } from "react";
import { Dialog } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import type { StuckQuestion } from "./useStuckQuestion.ts";

//
// Props.
//

interface StuckDialogProps {
  readonly question: StuckQuestion;
  readonly onWait: () => void;
  readonly onForceQuit: () => void;
}

//
// Component.
//

export const StuckDialog: FC<StuckDialogProps> = props => {
  const { question, onWait, onForceQuit } = props;
  const { appName } = question;

  return (
    <Dialog title={t`Not Answering`} description={t`${appName} is not answering. You can wait for it, or force it to quit. What it has not saved is then lost.`}
      confirmLabel={t`Force Quit`} cancelLabel={t`Wait`} loss="warned" hasOwnSurface isUnasked testID="stuck-question" onConfirm={onForceQuit} onCancel={onWait} />
  );
};

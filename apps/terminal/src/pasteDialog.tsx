// A paste that the program would receive as keystrokes (T2809).
import type { FC } from "react";
import { Dialog } from "@rouge-kit/components";
import { plural, t } from "@rouge-kit/intl";

//
// Props.
//

interface PasteDialogProps {
  readonly lines: number;
  readonly onAnswer: (shouldPaste: boolean) => void;
}

//
// Component.
//

export const PasteDialog: FC<PasteDialogProps> = props => {
  const { lines, onAnswer } = props;

  return (
    <Dialog
      title={t`Paste into Terminal?`}
      description={t`${plural(lines, {
        _1: "Pasting # line with a final line break may run the command right away.",
        other: "Pasting # lines may run commands right away.",
      })}`}
      confirmLabel={t`Paste`}
      isDestructive
      testID="terminal-paste"
      onConfirm={() => onAnswer(true)}
      onCancel={() => onAnswer(false)}
    />
  );
};

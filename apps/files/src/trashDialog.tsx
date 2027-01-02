import type { FC } from "react";
import { CommandScope } from "@rouge-kit/commands";
import { Dialog } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";
import { keyLabel, type TrashProblem, type TrashQuestion } from "./useTrash.ts";

//
// Constants.
//

function problemText(problem: TrashProblem): Text {
  switch (problem) {
    case "noTrash": return t`Files can’t access Trash for this account. Try signing out and back in.`;
    case "gone": return t`The item in Trash has changed. Check Trash and try again.`;
    case "otherFolder": return t`Files can’t put this item back because its original folder is gone or has been replaced.`;
    case "unverified": return t`Files couldn’t verify where to put this item back.`;
    case "restoredUnverified":
      return t`Files moved the item out of Trash but couldn’t verify it in the original folder. Check the folder.`;
    case "unknown": return t`Files couldn’t confirm whether the item was put back. Check Trash and the original folder.`;
    case "denied": return t`You don’t have permission to make this change.`;
    case "noSpace": return t`There isn’t enough space on the disk.`;
    case "tooLong": return t`Files can’t keep both because the new name would be too long.`;
    case "failed": return t`Files couldn’t make the change. Check the folder and try again.`;
  }
}

//
// Props.
//

interface TrashDialogProps {
  readonly question: TrashQuestion | undefined;
  readonly problem: TrashProblem | undefined;
  readonly testID: string;
  readonly onConfirm: () => void;
  readonly onCancel: () => void;
}

//
// Component.
//

export const TrashDialog: FC<TrashDialogProps> = props => {
  const { question, problem, testID, onConfirm, onCancel } = props;
  const name = question ? question.item.label ?? question.item.name : "";
  const folder = question?.item.folder ? question.item.folder.split("/").map(keyLabel).join("/") : t.string`Files`;
  const otherName = question?.otherLabel ?? "";

  return (
    <CommandScope name="trash" isModal>
      {question ? (
        <Dialog
          title={question.item.kind === "directory" ? t`Keep Both Items?` : t`Keep Both Files?`}
          description={question.item.kind === "directory"
            ? t`“${name}” already exists in ${folder}. Put back the folder from Trash as “${otherName}”?`
            : t`“${name}” already exists in ${folder}. Put back the file from Trash as “${otherName}”?`}
          confirmLabel={t`Keep Both`}
          testID={testID}
          onConfirm={onConfirm}
          onCancel={onCancel}
        />
      ) : problem ? (
        <Dialog
          title={problem === "noTrash" ? t`Trash Unavailable` : t`Trash`}
          description={problemText(problem)}
          testID={testID}
          onConfirm={onConfirm}
        />
      ) : undefined}
    </CommandScope>
  );
};

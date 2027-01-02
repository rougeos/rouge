import type { FC } from "react";
import { CommandScope } from "@rouge-kit/commands";
import { Dialog } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";
import { followed, nameList, told } from "./dialogText.ts";
import { keyLabel, type TrashProblem, type TrashQuestion, type TrashReport } from "./useTrash.ts";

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

// Why those that were tried stayed, where one sentence holds for all of them.
function reasonText(failed: TrashReport["left"]): Text | undefined {
  const reasons = new Set(failed.flatMap(entry => entry.problem ?? []));
  const [reason] = reasons;
  if (!reason) return;
  if (failed.length === 1) return problemText(reason);
  if (reasons.size > 1) return t`Check Trash.`;
  if (reason === "denied" || reason === "noSpace" || reason === "noTrash") return problemText(reason);
  return reason === "otherFolder" ? t`Their original folders are gone or have been replaced.` : t`Check Trash.`;
}

// Several: how far it got, which were not put back and why, and which were not tried. One whose move
// was not answered for, or not verified, is never said to be in Trash.
function reportText({ done, total, left, hasLeftView }: TrashReport): Text {
  const unknown = left.filter(entry => entry.problem === "unknown");
  const unverified = left.filter(entry => entry.problem === "restoredUnverified");
  const untried = left.filter(entry => !entry.problem);
  const failed = left.filter(entry => entry.problem
    && entry.problem !== "unknown" && entry.problem !== "restoredUnverified");
  const said: Text[] = [];
  if (done) {
    said.push(t`Put back ${done} of ${total} items.`);
  } else if (!unknown.length && !unverified.length) {
    said.push(t`Nothing was put back.`);
  }
  if (unverified.length) {
    const names = nameList(unverified);
    said.push(t`Files moved ${names} out of Trash but couldn’t verify the original folder.`);
  }
  if (unknown.length) {
    const names = nameList(unknown);
    said.push(t`Files couldn’t confirm whether ${names} was put back.`);
  }
  if (failed.length) {
    const names = nameList(failed);
    said.push(t`Files didn’t put back ${names}.`);
    const reason = reasonText(failed);
    if (reason) said.push(reason);
  }
  if (untried.length) {
    const names = nameList(untried);
    said.push(t`Not tried: ${names}.`);
  }
  if (hasLeftView) said.push(t`You left the folder before it finished.`);
  return said.reduce(followed);
}

//
// Props.
//

interface TrashDialogProps {
  readonly question: TrashQuestion | undefined;
  readonly problem: TrashProblem | TrashReport | undefined;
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
  const tried = typeof problem === "object" ? problem.left.flatMap(entry => entry.problem ?? []) : problem ? [problem] : [];
  const isUnavailable = tried.length > 0 && tried.every(reason => reason === "noTrash");

  return (
    <CommandScope name="trash" isModal>
      {/* Two dialogs, by their keys: a press meant for the question must not answer the report after it. */}
      {question ? (
        <Dialog
          key="question"
          title={question.item.kind === "directory" ? t`Keep Both Items?` : t`Keep Both Files?`}
          description={told(question.item.kind === "directory"
            ? t`“${name}” already exists in ${folder}. Put back the folder from Trash as “${otherName}”?`
            : t`“${name}” already exists in ${folder}. Put back the file from Trash as “${otherName}”?`, question.twin)}
          confirmLabel={t`Keep Both`}
          isUnasked
          testID={testID}
          onConfirm={onConfirm}
          onCancel={onCancel}
        />
      ) : problem ? (
        <Dialog
          key="report"
          title={isUnavailable ? t`Trash Unavailable` : t`Trash`}
          description={typeof problem === "object" ? reportText(problem) : problemText(problem)}
          isUnasked
          testID={testID}
          onConfirm={onConfirm}
        />
      ) : undefined}
    </CommandScope>
  );
};

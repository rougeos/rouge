import type { FC } from "react";
import { CommandScope } from "@rouge-kit/commands";
import { Dialog } from "@rouge-kit/components";
import { plural, t, type Text } from "@rouge-kit/intl";
import { followed, nameList, told } from "./dialogText.ts";
import type { ConfirmedTrash, TrashRemoval } from "./folderCache.ts";
import type { RemovalProblem, RemovalQuestion } from "./useTrashRemoval.ts";

//
// Constants.
//

function reasonText(reason: TrashRemoval["left"][number]["reason"]): Text {
  switch (reason) {
    case "changed": return t`The item in Trash has changed. Check Trash and try again.`;
    case "kept": return t`It was changed while Files was deleting it, and what is new was kept.`;
    case "denied": return t`You don’t have permission to make this change.`;
    case "otherDisk": return t`Part of it is on another disk.`;
    case "noTrash": return t`Files can’t access Trash for this account. Try signing out and back in.`;
    case "failed": case "unknown": case "stopped": return t`Check Trash and try again.`;
  }
}

// Of several that the person chose: what stayed is named, and what had left meanwhile.
function chosenText({ gone, left }: RemovalProblem): Text {
  const names = nameList(left.map(entry => entry.item));
  const shared = (left[0].reason === "denied" || left[0].reason === "noTrash")
    && left.every(entry => entry.reason === left[0].reason);
  const said = left.some(entry => entry.isPartly || entry.reason === "unknown")
    ? followed(
      followed(t`Files couldn’t finish deleting ${names}.`, t`Some items may be gone or missing contents.`),
      t`Check Trash.`,
    )
    : followed(t`Files didn’t delete ${names}.`, shared ? reasonText(left[0].reason) : t`Check Trash.`);
  if (!gone.length) return said;
  const absent = nameList(gone);
  return followed(said, t`No longer in Trash: ${absent}.`);
}

// What is said of what stayed, short. Of the whole Trash: no names and no counts by reason. "Still in
// Trash" is said only of an item that Kit answered for.
function problemText(problem: RemovalProblem): Text {
  const { kind, gone, left } = problem;
  const [first] = left;
  if (kind === "delete" && (left.length > 1 || left.length && gone.length)) {
    return chosenText(problem);
  }
  if (left.length > 1) {
    if (left.some(entry => entry.isPartly || entry.reason === "unknown")) {
      return followed(
        followed(t`Files couldn’t delete everything.`, t`Some items may be gone or missing contents.`),
        t`Check Trash.`,
      );
    }
    const count = left.length;
    // A reason that holds for all of them and reads so is said; else where to look.
    const shared = (first.reason === "denied" || first.reason === "noTrash")
      && left.every(entry => entry.reason === first.reason);
    return followed(
      t`${plural(count, { one: "Files didn’t delete # item.", other: "Files didn’t delete # items." })}`,
      shared ? reasonText(first.reason) : t`Check Trash.`,
    );
  }
  if (first) {
    const { item: { name }, reason, isPartly } = first;
    if (reason === "unknown") {
      return followed(told(t`Files couldn’t confirm whether “${name}” was deleted.`, first.item.twin), t`Check Trash.`);
    }
    const isThere = isPartly || reason === "denied" || reason === "kept" || reason === "otherDisk";
    const said = told(isThere ? t`“${name}” is still in Trash.` : t`Files didn’t delete “${name}”.`, first.item.twin);
    return followed(isPartly ? followed(said, t`Some of its contents may already be deleted.`) : said, reasonText(reason));
  }
  const { name } = gone[0];
  if (gone.length === 1) {
    return followed(told(t`“${name}” was no longer in Trash.`, gone[0].twin), t`Files didn’t delete it.`);
  }
  const count = gone.length;
  return followed(followed(
    t`${plural(count, { one: "# item was no longer in Trash.", other: "# items were no longer in Trash." })}`,
    t`Files didn’t delete them.`,
  ), told(t`The first is “${name}”.`, gone[0].twin));
}

//
// Props.
//

interface RemovalDialogProps {
  readonly question: RemovalQuestion | undefined;
  readonly problem: RemovalProblem | undefined;
  readonly testID: string;
  readonly onConfirm: () => void;
  readonly onCancel: () => void;
}

//
// Component.
//

export const RemovalDialog: FC<RemovalDialogProps> = props => {
  const { question, problem, testID, onConfirm, onCancel } = props;
  // Delete Immediately counts what can be deleted. What is already known to have changed, or cannot
  // be proven, is not in the number: it stays, and is named afterwards.
  const items: readonly ConfirmedTrash[] = question?.kind === "delete"
    ? question.items.filter(item => typeof item.proof !== "string") : question?.items ?? [];
  const count = items.length;
  const first = items[0];
  const name = first?.name ?? "";
  const hasFolders = items.some(item => item.isFolder);

  return (
    <CommandScope name="trash" isModal>
      {/* The report is a dialog of its own, by its key: a press meant for the question must not answer it. */}
      {question?.kind === "empty" ? (
        <Dialog
          key="question"
          title={t`Empty Trash?`}
          description={hasFolders ? t`${plural(count, {
            one: "# folder in Trash will be permanently deleted, including everything in it when deletion starts.",
            other: "All # items in Trash will be permanently deleted, including everything in each folder when deletion starts.",
          })} You can’t undo this.` : t`${plural(count, {
            one: "# item in Trash will be permanently deleted.",
            other: "All # items in Trash will be permanently deleted.",
          })} You can’t undo this.`}
          confirmLabel={t`Empty Trash`}
          loss="chosen"
          isUnasked
          hasNoDefaultButton={question.isFromLaunch}
          testID={testID}
          onConfirm={onConfirm}
          onCancel={onCancel}
        />
      ) : question ? (
        <Dialog
          key="question"
          title={t`Delete Immediately?`}
          description={followed(count > 1 ? hasFolders
            ? t`${plural(count, {
              one: "# item will be permanently deleted, including everything in each folder when deletion starts.",
              other: "# items will be permanently deleted, including everything in each folder when deletion starts.",
            })}`
            : t`${plural(count, { one: "# item will be permanently deleted.", other: "# items will be permanently deleted." })}`
            : told(first?.isFolder
              ? t`The folder “${name}” will be permanently deleted, including everything in it when deletion starts.`
              : t`“${name}” will be permanently deleted.`, first?.twin), t`You can’t undo this.`)}
          confirmLabel={t`Delete Immediately`}
          loss="chosen"
          isUnasked
          testID={testID}
          onConfirm={onConfirm}
          onCancel={onCancel}
        />
      ) : problem ? (
        <Dialog
          key="report"
          title={problem.left.length && !problem.gone.length && problem.left.every(entry => entry.reason === "noTrash") ? t`Trash Unavailable` : t`Couldn’t Delete`}
          description={problemText(problem)}
          isUnasked
          testID={testID}
          onConfirm={onCancel}
        />
      ) : undefined}
    </CommandScope>
  );
};

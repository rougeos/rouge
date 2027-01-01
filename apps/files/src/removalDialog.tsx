import type { FC } from "react";
import { CommandScope } from "@rouge-kit/commands";
import { Dialog } from "@rouge-kit/components";
import { plural, t, type Text } from "@rouge-kit/intl";
import type { TrashRemoval } from "./folderCache.ts";
import type { RemovalQuestion } from "./useTrashRemoval.ts";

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
    case "failed": case "unknown": case "stopped": return t`Files couldn’t delete it. Check Trash and try again.`;
  }
}

// Two whole sentences, one after the other.
function followed(text: Text, next: Text): Text {
  return t`${text} ${next}`;
}

// How far it got, what is left, and why. Never "nothing" where that is not known.
function problemText({ removed, left }: TrashRemoval): Text {
  const [first] = left;
  const name = first.item.name;
  const done = removed.length;
  const total = done + left.length;
  const count = left.length;
  let text: Text;
  if (first.reason === "unknown") {
    text = t`Files couldn’t confirm whether “${name}” was deleted. Check Trash.`;
    const rest = count - 1;
    if (rest) {
      text = followed(text, t`${plural(rest, { one: "# other item is still in Trash.", other: "# other items are still in Trash." })}`);
    }
  } else {
    text = count === 1 ? t`“${name}” is still in Trash.`
      : followed(t`${plural(count, { one: "# item is still in Trash.", other: "# items are still in Trash." })}`,
        t`The first is “${name}”.`);
    if (first.isPartly) {
      text = followed(text, t`Some of its contents may already be deleted.`);
    }
    text = followed(text, reasonText(first.reason));
  }
  const isUnsure = left.some(entry => entry.isPartly || entry.reason === "unknown");
  if (done) {
    return followed(t`Deleted ${done} of ${total} items.`, text);
  }
  return isUnsure ? text : followed(t`Nothing was deleted.`, text);
}

//
// Props.
//

interface RemovalDialogProps {
  readonly question: RemovalQuestion | undefined;
  readonly problem: TrashRemoval | undefined;
  readonly testID: string;
  readonly onConfirm: () => void;
  readonly onCancel: () => void;
}

//
// Component.
//

export const RemovalDialog: FC<RemovalDialogProps> = props => {
  const { question, problem, testID, onConfirm, onCancel } = props;
  const count = question?.items.length ?? 0;
  const first = question?.items[0];
  const name = first?.name ?? "";
  const hasFolders = !!question?.items.some(item => item.isFolder);

  return (
    <CommandScope name="trash" isModal>
      {question?.kind === "empty" ? (
        <Dialog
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
          testID={testID}
          onConfirm={onConfirm}
          onCancel={onCancel}
        />
      ) : question ? (
        <Dialog
          title={t`Delete Immediately?`}
          description={first?.isFolder
            ? t`The folder “${name}” will be permanently deleted, including everything in it when deletion starts. You can’t undo this.`
            : t`“${name}” will be permanently deleted. You can’t undo this.`}
          confirmLabel={t`Delete Immediately`}
          loss="chosen"
          testID={testID}
          onConfirm={onConfirm}
          onCancel={onCancel}
        />
      ) : problem ? (
        <Dialog
          title={problem.left[0]?.reason === "noTrash" ? t`Trash Unavailable` : t`Couldn’t Delete`}
          description={problemText(problem)}
          testID={testID}
          onConfirm={onCancel}
        />
      ) : undefined}
    </CommandScope>
  );
};

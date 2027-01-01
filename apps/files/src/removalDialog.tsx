import type { FC } from "react";
import { CommandScope } from "@rouge-kit/commands";
import { Dialog } from "@rouge-kit/components";
import { plural, t, type Text } from "@rouge-kit/intl";
import { fileDate } from "./filesTable.tsx";
import type { ConfirmedTrash, TrashRemoval } from "./folderCache.ts";
import { keyLabel } from "./useTrash.ts";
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
    case "failed": case "unknown": case "stopped": return t`Check Trash and try again.`;
  }
}

// Two whole sentences, one after the other.
function followed(text: Text, next: Text): Text {
  return t`${text} ${next}`;
}

// What tells an item from another of its name.
function told(text: Text, { twin }: ConfirmedTrash): Text {
  if (!twin) return text;
  const folder = twin.folder === undefined ? t.string`Unknown`
    : twin.folder ? twin.folder.split("/").map(keyLabel).join("/") : t.string`Files`;
  const date = twin.trashedAt === undefined ? t.string`Unknown` : fileDate(twin.trashedAt);
  const from = twin.show === "date" ? text : followed(text, t`Original folder: ${folder}.`);
  return twin.show === "folder" ? from : followed(from, t`Date trashed: ${date}.`);
}

// What is said of what stayed, short. Of several: no names and no counts by reason. "Still in Trash"
// is said only of an item that Kit answered for.
function problemText({ gone, left }: TrashRemoval): Text {
  const [first] = left;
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
      return followed(told(t`Files couldn’t confirm whether “${name}” was deleted.`, first.item), t`Check Trash.`);
    }
    const isThere = isPartly || reason === "denied" || reason === "kept" || reason === "otherDisk";
    const said = told(isThere ? t`“${name}” is still in Trash.` : t`Files didn’t delete “${name}”.`, first.item);
    return followed(isPartly ? followed(said, t`Some of its contents may already be deleted.`) : said, reasonText(reason));
  }
  const { name } = gone[0];
  if (gone.length === 1) {
    return followed(told(t`“${name}” was no longer in Trash.`, gone[0]), t`Files didn’t delete it.`);
  }
  const count = gone.length;
  return followed(followed(
    t`${plural(count, { one: "# item was no longer in Trash.", other: "# items were no longer in Trash." })}`,
    t`Files didn’t delete them.`,
  ), told(t`The first is “${name}”.`, gone[0]));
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
          description={followed(told(first?.isFolder
            ? t`The folder “${name}” will be permanently deleted, including everything in it when deletion starts.`
            : t`“${name}” will be permanently deleted.`, first!), t`You can’t undo this.`)}
          confirmLabel={t`Delete Immediately`}
          loss="chosen"
          testID={testID}
          onConfirm={onConfirm}
          onCancel={onCancel}
        />
      ) : problem ? (
        <Dialog
          title={problem.left.length && !problem.gone.length && problem.left.every(entry => entry.reason === "noTrash") ? t`Trash Unavailable` : t`Couldn’t Delete`}
          description={problemText(problem)}
          testID={testID}
          onConfirm={onCancel}
        />
      ) : undefined}
    </CommandScope>
  );
};

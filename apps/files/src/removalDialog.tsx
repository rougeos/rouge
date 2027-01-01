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
    case "failed": case "unknown": case "stopped": return t`Files couldn’t delete it. Check Trash and try again.`;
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

// What became of each item. Nothing is said of one item that is true only of another: "still in
// Trash" only where that is known, and a reason only beside the item it belongs to.
function problemText({ removed, gone, left }: TrashRemoval): Text {
  const parts: Text[] = [];
  const done = removed.length;
  const total = done + gone.length + left.length;
  // The one named: one with no answer comes first, as it is the one to look for.
  const lead = left.find(entry => entry.reason === "unknown") ?? left[0];
  if (done) {
    parts.push(t`Deleted ${done} of ${total} items.`);
  } else if (!gone.length && lead && !["unknown", "changed", "noTrash"].includes(lead.reason)
    && !left.some(entry => entry.isPartly || entry.reason === "unknown")) {
    parts.push(t`Nothing was deleted.`);
  }
  if (lead) {
    const { item: { name }, reason, isPartly } = lead;
    if (reason === "unknown") {
      parts.push(told(t`Files couldn’t confirm whether “${name}” was deleted.`, lead.item));
    } else if (reason === "changed" || reason === "noTrash") {
      parts.push(told(t`“${name}” was not deleted.`, lead.item), reasonText(reason));
    } else {
      parts.push(told(t`“${name}” is still in Trash.`, lead.item));
      if (isPartly) {
        parts.push(t`Some of its contents may already be deleted.`);
      }
      parts.push(reasonText(reason));
    }
    const rest = left.filter(entry => entry !== lead);
    const there = rest.filter(entry => !["unknown", "changed", "noTrash"].includes(entry.reason)).length;
    const kept = rest.filter(entry => entry.reason === "changed" || entry.reason === "noTrash").length;
    const unsure = rest.filter(entry => entry.reason === "unknown").length;
    const partly = rest.filter(entry => entry.isPartly).length;
    if (there) {
      parts.push(t`${plural(there, { one: "# other item is still in Trash.", other: "# other items are still in Trash." })}`);
    }
    if (kept) {
      parts.push(t`${plural(kept, { one: "# other item was not deleted.", other: "# other items were not deleted." })}`);
    }
    if (unsure) {
      parts.push(t`${plural(unsure, {
        one: "It is not known whether # other item was deleted.", other: "It is not known whether # other items were deleted.",
      })}`);
    }
    if (partly) {
      parts.push(t`${plural(partly, {
        one: "Some contents of # other item may already be deleted.",
        other: "Some contents of # other items may already be deleted.",
      })}`);
    }
    // The reasons that already say so are left to say it.
    if ((rest.length || reason === "unknown") && !["changed", "failed", "stopped"].includes(reason)) {
      parts.push(t`Check Trash.`);
    }
  }
  if (gone.length === 1) {
    const { name } = gone[0];
    parts.push(told(t`“${name}” was no longer in Trash.`, gone[0]), t`Files didn’t delete it.`);
  } else if (gone.length) {
    const { name } = gone[0];
    const count = gone.length;
    parts.push(
      t`${plural(count, { one: "# item was no longer in Trash.", other: "# items were no longer in Trash." })}`,
      t`Files didn’t delete them.`, told(t`The first is “${name}”.`, gone[0]),
    );
  }
  return parts.reduce(followed);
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

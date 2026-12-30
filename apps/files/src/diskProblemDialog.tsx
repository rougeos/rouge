// What Files says when a drive could not be ejected or opened (T2031). A drive
// that an app still uses is the system's to say, in its own dialog (T111).
import type { FC } from "react";
import { CommandScope } from "@rouge-kit/commands";
import { Dialog } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import type { ExternalDisk, ExternalDisksController } from "./useExternalDisks.ts";

//
// Props.
//

interface DiskProblemDialogProps {
  readonly disk: ExternalDisk;
  readonly kind: NonNullable<ExternalDisksController["problem"]>["kind"];
  readonly testID: string;
  readonly onTryAgain: () => void;
  readonly onCancel: () => void;
}

//
// Component.
//

export const DiskProblemDialog: FC<DiskProblemDialogProps> = props => {
  const { disk, kind, testID, onTryAgain, onCancel } = props;
  // The drive is named as its eject button names it: by its number where two share a name.
  const { name, number } = disk;
  const description = kind === "open"
    ? number === undefined ? t`“${name}” couldn’t be opened.` : t`Disk ${number} couldn’t be opened.`
    : kind === "write"
      ? number === undefined
        ? t`“${name}” couldn’t be ejected. Some changes may not be saved on it.`
        : t`Disk ${number} couldn’t be ejected. Some changes may not be saved on it.`
      : number === undefined
        ? t`“${name}” couldn’t be ejected. Don’t unplug it yet.`
        : t`Disk ${number} couldn’t be ejected. Don’t unplug it yet.`;

  return (
    <CommandScope name="disk" isModal>
      <Dialog
        title={kind === "open" ? t`Disk Not Opened` : t`Disk Not Ejected`}
        description={description}
        confirmLabel={t`Try Again`}
        isUnasked
        testID={testID}
        onConfirm={onTryAgain}
        onCancel={onCancel}
      />
    </CommandScope>
  );
};

// The second piece of T111, drawn and not yet asked for: before an eject, an app that was handed a file
// on the disk and still runs, with nothing open. It refuses nothing, and a later save of its could fail.
import type { FC } from "react";
import { Dialog } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";

//
// Props.
//

interface DiskGivenDialogProps {
  readonly disk: Text;
  /** By name. */
  readonly apps: readonly string[];
  readonly onEject: () => void;
  readonly onCancel: () => void;
}

//
// Component.
//

export const DiskGivenDialog: FC<DiskGivenDialogProps> = props => {
  const { disk, apps, onEject, onCancel } = props;
  const app = apps[0] ?? "";
  const description = apps.length === 1
    ? t`${app} was given a file on “${disk}” and is still running. If you eject now, it may not be able to save that file.`
    : t`Apps that are still running were given files on “${disk}”. If you eject now, they may not be able to save those files.`;

  return (
    <Dialog title={t`Eject Disk?`} description={description} confirmLabel={t`Eject Anyway`} loss="warned" testID="disk-given" onConfirm={onEject} onCancel={onCancel} />
  );
};

// A disk as the person knows it: its maker and model, its size, and what is on it.
import { formatSize, t, type Text } from "@rouge-kit/intl";
import { cleaned } from "@rouge-kit/system";
import type { InstallerDisk } from "@rouge-kit/system/installer";

// The model and the serial number are the hardware's own text: nothing in them breaks a line or turns the
// writing around.
export function diskName({ model: told, sizeBytes }: InstallerDisk): Text {
  const size = formatSize(sizeBytes);
  const model = cleaned(told ?? "");
  return model ? t`${model} (${size})` : t`Disk with no name (${size})`;
}

export function diskHolds({ holds, serial: told }: InstallerDisk): readonly Text[] {
  const words = holds.map(kind => {
    switch (kind) {
      case "windows": return t`Has Windows on it`;
      case "linux": return t`Has a Linux system on it`;
      case "lvm": return t`Has a set of volumes on it`;
      case "encrypted": return t`Has something encrypted on it`;
      case "files": return t`Has files on it`;
      default: return t`Has something on it that this stick cannot read`;
    }
  });
  // Two disks of one model and size are told apart by this.
  const serial = cleaned(told ?? "");
  return serial ? [...words, t`Serial number ${serial}`] : words;
}

export function isOffered({ verdict }: InstallerDisk): boolean {
  return verdict === "erase" || verdict === "erase_named" || verdict === "erase_shared";
}

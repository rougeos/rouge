// The words of each thing that the service tells by a code (its interface file has the list). A code that
// is not known here gets a general sentence: the service's own English one is never shown.
import { formatSize, t, type Text } from "@rouge-kit/intl";
import type { InstallerNote } from "@rouge-kit/system/installer";

export function noteWords({ code, names }: InstallerNote): Text {
  switch (code) {
    // Why nothing can be installed on this computer.
    case "no_chip": return t`This computer has no security chip, or it is switched off. You can switch it on in the computer's own settings.`;
    case "chip_unusable": return t`This computer's security chip does not work with Rouge.`;
    case "chip_of_windows": return t`This computer's security chip does not work with Rouge. Do not clear the chip: a drive of Windows in this computer would be locked.`;
    case "not_uefi": return t`This computer starts in an old way. Switch it to UEFI in its own settings.`;
    case "low_memory": {
      const needed = formatSize(Number(names.needed_bytes));
      const memory = formatSize(Number(names.memory_bytes));
      return t`This computer has too little memory: Rouge needs ${needed}, and it has ${memory}.`;
    }
    case "source": return t`This stick is damaged. Make a new one.`;
    // Why a disk is not offered.
    case "unreadable": return t`This disk cannot be read.`;
    case "running": return t`The installer runs from this disk.`;
    case "running_unknown": return t`Which disk the installer runs from cannot be told.`;
    case "partition": return t`This is a part of a disk, not a whole one.`;
    case "kind": return t`This is not a plain disk.`;
    case "sector_size": return t`Rouge cannot use a disk of this kind.`;
    case "too_small": {
      const needed = formatSize(Number(names.needed_bytes));
      return t`This disk is too small: Rouge needs ${needed}.`;
    }
    case "read_only": return t`This disk is write-protected.`;
    case "in_use": return t`This disk is in use.`;
    case "firmware_raid": return t`The computer's firmware made this disk part of a RAID set.`;
    case "member": return t`This disk is one of a set.`;
    // Why a disk is shared.
    case "set":
    case "set_raid": return t`This disk belongs to a set with other disks. Erasing it can lose what is on them too.`;
    // Why a call failed, and how an installation ended.
    case "cannot_check": return t`The computer or the disk could not be checked.`;
    case "disk_changed": return t`The disks are not as they were. Choose again.`;
    case "restart": return t`The computer could not be restarted. Switch it off and on again.`;
    case "start": return t`The installation could not be started.`;
    case "not_started": return t`The installation failed before anything was changed.`;
    case "stopped": return t`The installation was stopped.`;
    case "erasing": return t`The disk could not be erased.`;
    case "formatting": return t`The disk could not be prepared.`;
    case "copying": return t`Rouge could not be copied to the disk.`;
    case "installing": return t`Rouge could not be installed.`;
    case "verifying": return t`What was installed did not pass its check.`;
    case "finishing": return t`The installation could not be finished.`;
    case "discard_stuck": return t`The disk did not finish erasing. Switch the computer off.`;
    case "room_short": return t`This disk does not have the room that Rouge needs.`;
    // What a good installation could not do.
    case "start_menu": return t`This computer's start list could not be changed. If Rouge does not start by itself, choose it in the computer's own start menu, often with F12, F11, F9 or Esc right after switching on.`;
    default: return t`Something went wrong that this stick has no words for.`;
  }
}

// What to know before the last question.
export function warningWords({ code, names }: InstallerNote): Text {
  switch (code) {
    case "little_room": {
      const left = formatSize(Number(names.left_bytes));
      const suggested = formatSize(Number(names.suggested_bytes));
      return t`This disk is small for Rouge: about ${left} will be left for your files. A disk of ${suggested} or more is better.`;
    }
    case "keys_delete_platform_only": return t`To protect how this computer starts, delete only the platform key in the computer's own settings before you install Rouge. Keep the other keys: Windows needs them to start.`;
    case "keys_gone": return t`This computer's list of trusted keys is empty, so Windows may not start while Secure Boot is on. Before you install Rouge, restore the factory keys in the computer's own settings, then delete only the platform key there.`;
    default: return t`There is more to know about this disk or this computer, and this stick has no words for it.`;
  }
}

// Why the computer's start-up keys are not set, on an installation that is good. No advice: with the factory
// keys back and Secure Boot on, Rouge would not start any more, and only the stick writes ours.
export function keysWords(note: InstallerNote | undefined): Text {
  switch (note?.code) {
    case "windows_would_not_start": return t`Windows would not start with Secure Boot under the keys this computer holds, so none were changed. Rouge works all the same.`;
    case "windows_keys_missing": return t`This computer lacks a key that Windows needs for later security updates, so no keys were changed. Rouge works all the same.`;
    default: return t`This computer's start-up keys could not be set. Rouge works all the same, but its start is not protected.`;
  }
}

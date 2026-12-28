// The words for a disk and a volume, the same in every app and on the desktop. A name is a stranger's
// text: it stands in an isolate, without the characters that turn the direction of writing, so that
// it cannot reorder what is around it.
import { formatSize, t, type Text } from "@rouge-kit/intl";
import type { Disk, DiskKind, Volume } from "./disksState.ts";

const isolated = (text: string): string => `\u2068${text.replace(/[\u202A-\u202E\u2066-\u2069]/g, "")}\u2069`;

const numbered = (name: Text, number: number): Text =>
  number > 1 ? t({ note: "Two disks or volumes have the same name: this is the second, third and so on" })`${name} (${number})` : name;

function unnamed(kind: DiskKind, bytes: number): Text {
  const size = formatSize(bytes);
  switch (kind) {
    case "stick":
      return t({ note: "A disk without a name: a USB flash drive, after its size" })`${size} USB Drive`;
    case "disk":
      return t({ note: "A disk without a name: an external hard disk or SSD, after its size" })`${size} Disk`;
    case "card":
      return t({ note: "A memory card without a name, after its size" })`${size} Card`;
    case "optical":
      return t({ note: "A CD, DVD or Blu-ray disc without a name" })`Disc`;
  }
}

/** A disk's name as a row or a sentence shows it: also of one that was ejected or has gone. */
export function diskName({ name, kind, size, number }: Pick<Disk, "name" | "kind" | "size" | "number">): Text {
  return numbered(name ? isolated(name.text) : unnamed(kind, size), number);
}

/** A volume's name, the same way. */
export function volumeName({ name, size: bytes, number }: Pick<Volume, "name" | "size" | "number">): Text {
  const size = formatSize(bytes);
  return numbered(name ? isolated(name.text) : t({ note: "A part of a disk without a label, after its size" })`${size} Volume`, number);
}

// What the made-up windows of T1604 show: a sidebar's places and a folder's files.
import { t, type Text } from "@rouge-kit/intl";
import { download, fileText, folder, house, image, monitor, music, type Icon } from "@rouge-kit/icons";

//
// Types.
//

interface RoundPlace {
  readonly id: string;
  readonly icon: Icon;
  readonly name: Text;
}

interface RoundFile {
  readonly id: string;
  readonly icon: Icon;
  readonly name: Text;
  readonly kind: Text;
}

//
// Constants.
//

export const PLACES: readonly RoundPlace[] = [
  { id: "home", icon: house, name: t`Home` },
  { id: "documents", icon: folder, name: t`Documents` },
  { id: "downloads", icon: download, name: t`Downloads` },
  { id: "pictures", icon: image, name: t`Pictures` },
  { id: "music", icon: music, name: t`Music` },
];
export const DEVICES: readonly RoundPlace[] = [{ id: "computer", icon: monitor, name: t`This Computer` }];

export const FILES: readonly RoundFile[] = [
  { id: "garden", icon: folder, name: t`Garden`, kind: t`Folder` },
  { id: "receipts", icon: folder, name: t`Receipts`, kind: t`Folder` },
  { id: "travel", icon: folder, name: t`Travel`, kind: t`Folder` },
  { id: "reading", icon: fileText, name: t`Reading list.txt`, kind: t`Plain Text` },
  { id: "sketch", icon: image, name: t`Sketch.png`, kind: t`PNG Image` },
  { id: "trip", icon: fileText, name: t`Trip itinerary.pdf`, kind: t`PDF Document` },
  { id: "lease", icon: fileText, name: t`Lease.pdf`, kind: t`PDF Document` },
  { id: "minutes", icon: fileText, name: t`Meeting notes.md`, kind: t`Markdown` },
  { id: "plan", icon: image, name: t`Floor plan.png`, kind: t`PNG Image` },
  { id: "recipes", icon: fileText, name: t`Recipe cards.pdf`, kind: t`PDF Document` },
  { id: "budget", icon: fileText, name: t`Budget 2026.csv`, kind: t`Spreadsheet` },
  { id: "letter", icon: fileText, name: t`Letter to the city.odt`, kind: t`Document` },
  { id: "song", icon: music, name: t`Interview, take 2.m4a`, kind: t`Audio` },
];

// The items of the round's lists (T1128): folders and a file of every kind, under made-up names.
import type { drawnIcons } from "@rouge-kit/components";

export interface FileItem {
  readonly id: keyof typeof drawnIcons;
  readonly name: string;
}

export const FILE_ITEMS: readonly FileItem[] = [
  { id: "documents", name: "Documents" },
  { id: "downloads", name: "Downloads" },
  { id: "projects", name: "Projects" },
  { id: "folder", name: "Harbor" },
  { id: "sheet", name: "Budget.ods" },
  { id: "code", name: "build.rs" },
  { id: "image", name: "Coast.png" },
  { id: "file", name: "disk.img" },
  { id: "video", name: "Ferry.mp4" },
  { id: "pdf", name: "Lease.pdf" },
  { id: "text", name: "Notes.txt" },
  { id: "archive", name: "Photos.zip" },
  { id: "audio", name: "Rain.flac" },
  { id: "slides", name: "Talk.odp" },
];

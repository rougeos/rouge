// What a folder of the person's is called in a row (T2891): the last part of its name, or a
// standard folder's own name; and where it is, for two of the same name.
import { t } from "@rouge-kit/intl";
import type { FolderKind } from "@rouge-kit/components";

const STANDARD: Readonly<Record<string, { readonly kind?: FolderKind; readonly name: () => string; readonly dir: string }>> = {
  "xdg-documents": { kind: "documents", name: () => t.string`Documents`, dir: "Documents" },
  "xdg-download": { kind: "downloads", name: () => t.string`Downloads`, dir: "Downloads" },
  "xdg-pictures": { name: () => t.string({ context: "folder" })`Pictures`, dir: "Pictures" },
  "xdg-music": { name: () => t.string({ context: "folder" })`Music`, dir: "Music" },
  "xdg-videos": { name: () => t.string({ context: "folder" })`Videos`, dir: "Videos" },
  "xdg-desktop": { name: () => t.string({ context: "folder" })`Desktop`, dir: "Desktop" },
  "~/files/Projects": { kind: "projects", name: () => t.string`Projects`, dir: "Projects" },
};

/** Where a folder is, as `~/files/…` for all of them, so that two spellings of one compare. */
export function folderPath(name: string): string {
  const [first, ...below] = name.split("/");
  const standard = STANDARD[first!];
  return standard === undefined ? name : ["~/files", standard.dir, ...below].join("/");
}

export function folderTitle(name: string): string {
  return STANDARD[name]?.name() ?? name.slice(name.lastIndexOf("/") + 1);
}

export const folderKind = (name: string): FolderKind | undefined => STANDARD[name]?.kind;

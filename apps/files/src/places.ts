import { download, fileText, folderCode, folderUser } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { StandardFoldersController } from "./useStandardFolders.ts";

// The places of a Files window's sidebar and of Open and Save: Files, then each standard folder
// the account has.
export function placesOf(destinations: StandardFoldersController["destinations"]) {
  return [
    { kind: "files" as const, path: "/", label: t.string`Files`, icon: folderUser },
    ...destinations.map(({ kind, path }) => {
      switch (kind) {
        case "documents":
          return { kind, path, label: t.string`Documents`, icon: fileText };
        case "downloads":
          return { kind, path, label: t.string`Downloads`, icon: download };
        case "projects":
          return { kind, path, label: t.string`Projects`, icon: folderCode };
      }
    }),
  ];
}

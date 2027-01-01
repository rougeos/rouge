// What the Settings window calls a page of Storage that is gone into.
import { t } from "@rouge-kit/intl";
import type { StoragePage } from "./storageBreakdown.tsx";
import type { StorageReport } from "./useStorage.ts";

export function storageTitle(page: StoragePage, report: StorageReport | undefined) {
  return page.kind === "app" ? report?.apps.find(app => app.id === page.id)?.name ?? t`App`
    : page.kind === "files" ? report?.folders.find(folder => folder.id === page.folderId)?.name ?? t`Your Files`
    : page.kind === "apps" ? t`Apps` : t`Storage`;
}

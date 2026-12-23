// Opening files in other apps, starting apps, and opening Settings at a page (README.md).
export { openFile, openFileWith } from "./openFile.ts";
export { MAX_FILES, openFiles, openFilesWith } from "./openFiles.ts";
export { startApp } from "./startApp.ts";
export { openSettings, type SettingsResult } from "./openSettings.ts";
export { readSettingsLink, type SettingsPage } from "./settingsLink.ts";
export { appsForFile } from "./appsForFile.ts";
export { appsForFiles } from "./appsForFiles.ts";
export type { FilePath } from "./filePath.ts";
export type { OpenOptions } from "./request.ts";
export type { AppsResult, ChoiceReason, DefaultFrom, FileFailure, OpenResult, SelectionAppsResult, StartResult, TargetApp } from "./results.ts";

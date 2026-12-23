// Opening files in other apps, and starting apps (README.md).
export { openFile, openFileWith } from "./openFile.ts";
export { MAX_FILES, openFiles, openFilesWith } from "./openFiles.ts";
export { startApp } from "./startApp.ts";
export { appsForFile } from "./appsForFile.ts";
export { appsForFiles } from "./appsForFiles.ts";
export type { FilePath } from "./filePath.ts";
export type { OpenOptions } from "./request.ts";
export type { AppsResult, ChoiceReason, DefaultFrom, FileFailure, OpenResult, SelectionAppsResult, StartResult, TargetApp } from "./results.ts";

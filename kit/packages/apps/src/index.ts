// Opening files in other apps, starting apps, opening Settings at a page, and other apps' file dialogs (README.md).
export { openFile, openFileWith } from "./openFile.ts";
export { MAX_FILES, openFiles, openFilesWith } from "./openFiles.ts";
export { startApp } from "./startApp.ts";
export { askApp } from "./askApp.ts";
export { takePress, type Press } from "./takePress.ts";
export { openSettings, type SettingsResult } from "./openSettings.ts";
export { openOwnSettings, type OwnSettingsResult } from "./openOwnSettings.ts";
export { BUILT_SETTINGS_PAGES, readSettingsLink, type AppSettingsPage, type SettingsPage } from "./settingsLink.ts";
export { appsForFile } from "./appsForFile.ts";
export { appsForFiles } from "./appsForFiles.ts";
export { appsForKind } from "./appsForKind.ts";
export { openableKinds } from "./openableKinds.ts";
export { saveDefaultApp } from "./saveDefaultApp.ts";
export { MAX_NAMES, matchFilters, type FileFilter, type FilterMatches, type MatchOptions, type MatchResult } from "./matchFilters.ts";
export { serveFileRequests } from "./serveFileRequests.ts";
export { showInFiles } from "./showInFiles.ts";
export { serveShowRequests } from "./serveShowRequests.ts";
export type { ProvenIdentity, ShowAnswer, ShownItem, ShowResult, ShowTurn } from "./showRequests.ts";
export type {
  ActiveRequest, FileAccess, FileAnswer, FileRequest, FileRequestServer, OpenRequest, Picked, PickedItem, PinnedChoice, PinResult,
  RequestTurn, SaveRequest, SaveSeveralRequest, Served,
} from "./fileRequests.ts";
export type { WindowParent } from "@rouge-kit/react";
export type { FilePath } from "./filePath.ts";
export type { OpenOptions } from "./request.ts";
export type {
  AppsOfKind, AppsResult, ChoiceReason, DefaultFrom, FileFailure, KindApps, KindResult, KindsResult, KindsUnavailable, OpenResult,
  SaveResult, SelectionAppsResult, StartResult, TargetApp,
} from "./results.ts";

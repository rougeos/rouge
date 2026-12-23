// @rouge-kit/system: system values for a TSX app (D228; the study is
// docs/proposals/system-values.md, the helper kit/system/README.md), and the app's own folders.
export { appFolders } from "./appFolders.ts";
export type { AppFolders } from "./appFolders.ts";
export { apps, folders, mediaPositionAt, player, power, sound } from "./sources.ts";
export type {
  AppIconFile, AppNames, Battery, BatteryState, HelperSource, MediaArtwork, MediaArtworkPixels, MediaPlayer, MediaPlayerAction, MediaPlayerState, MediaPlayerWrite, MediaPosition, NamedApp, OwnSource,
  SoundOutput, SoundOutputWrite, Source, SystemValue, WritableSource,
} from "./sources.ts";
export type { RunningApp } from "./runningApps.ts";
export type { FolderPath, StandardFolders } from "./standardFolders.ts";
export { useSystemValue } from "./useSystemValue.ts";
export { useSystemWrite } from "./useSystemWrite.ts";
export type { SystemRefusal, SystemWrite } from "./useSystemWrite.ts";
export { current, watch, write } from "./family.ts";
export type { WriteResult } from "./family.ts";

// @rouge-kit/system: system values for a TSX app (D228; the study is
// docs/proposals/system-values.md, the helper desktop/system/README.md), the app's own folders, and calls
// to the system's own services (T817).
export { cleaned, foreignName, isolated, unquoted } from "./strangerName.ts";
export { appFolders } from "./appFolders.ts";
export type { AppFolders } from "./appFolders.ts";
export { appHelper } from "./appHelper.ts";
export { readAppMenuRows } from "./appMenuRows.ts";
export type { AppMenuRow } from "./appMenuRows.ts";
export { startMenusReader } from "./menusReader.ts";
export type { MenusReader, MenusReaderOptions } from "./menusReader.ts";
export { askToEnd, forceQuit } from "./forceQuit.ts";
export { quit } from "./quit.ts";
export type { QuitAnswer, QuitAnswering } from "./quit.ts";
export { openStatusMenu } from "./statusMenu.ts";
export type { OpenedStatusMenu } from "./statusMenu.ts";
export { suspendComputer } from "./suspendComputer.ts";
export type { SleepResult } from "./suspendComputer.ts";
export { keyboardLayouts, layoutName, translatedLayout } from "./keyboardLayouts.ts";
export type { KeyboardLayout } from "./keyboardLayouts.ts";
export { useCitySearch } from "./useCitySearch.ts";
export { useCity } from "./useCity.ts";
export { CITIES_AT_MOST } from "./cities.ts";
export type { City, CityListFault, CityLookup, CityPlace, CitySearch } from "./cities.ts";
export { LEAVE_COVER_MS, leave, leaveService, prepareLeave } from "./leaveService.ts";
export type { LeaveEnd, LeaveFailure, LeaveHolder, LeaveOptions, LeaveState, PreparedLeave } from "./leaveService.ts";
export { appearance, appReopening, apps, brightness, computer, folders, keyboard, mediaPositionAt, networkSettings, loginSession, notices, player, power, screenLock, sound, statusIcons, storage, wallpaper } from "./sources.ts";
export type {
  AddedMethod, AppearanceSettings, AppearanceWrite, AppEnd, AppIconFile, AppNames, AppRun, AppRuns, Battery, BatteryState, BatteryWarning, ComputerKeyboard, TimeZoneList, ComputerName, HelperSource, Kept, KeyboardSettings, KeyboardWrite, MediaArtwork, MediaArtworkPixels, MediaPlayer, MediaPlayerAction, MediaPlayerState, MediaPlayerWrite, MediaPosition, NamedApp, NetworkSettings, NetworkSettingsWrite, OwnSource, Remembered, ReopenSettings, ReopenWrite, ScreenSettings, ScreenWrite, SessionNotices,
  SessionWork, SoundDevice, SoundDeviceKind, SoundDevices, SoundDevicesWrite, SoundOutput, SoundOutputWrite, Source, StatusIcon, StatusIcons, StatusMenu, StorageAccount, StorageFigure, StorageReason, StorageReport, SystemValue, WallpaperRefusal, WallpaperSettings, WallpaperWrite, WritableHelperSource, WritableOwnSource, WritableSource,
} from "./sources.ts";
export { soundDeviceName } from "./soundNames.ts";
export { checkComputerName } from "./computerName.ts";
export type { ComputerNameCheck } from "./computerName.ts";
export type { NamedSoundDevice } from "./soundNames.ts";
export type { RunningApp } from "./runningApps.ts";
export { batteryHistoryOver } from "./batteryValues.ts";
export type { BatteryHistory, BatteryHistoryPoint, BatteryHistorySpan, ChargeLimit, ChargeLimitWrite } from "./batteryValues.ts";
export type { SleepRecord } from "./sleepHistory.ts";
export { FILES_FOLDER } from "./standardFolders.ts";
export type { FolderPath, StandardFolders } from "./standardFolders.ts";
export { useSystemValue } from "./useSystemValue.ts";
export { useSystemWrite } from "./useSystemWrite.ts";
export type { SystemRefusal, SystemWrite } from "./useSystemWrite.ts";
export { brightnessStep, lights } from "./powerService.ts";
export type { AutomaticBrightness, AutomaticBrightnessWrite, DisplayBrightness, DisplayBrightnessWrite, Light } from "./powerService.ts";
export { current, watch, write } from "./family.ts";
export type { WriteResult } from "./family.ts";
export { callService, followService, isClosed } from "./serviceCall.ts";
export type {
  CallOptions, FollowOptions, NotSentReason, ServiceAddress, ServiceMethod, ServiceResult, ServiceSocket, UnknownReason,
} from "./serviceCall.ts";
export { openServiceStream } from "./serviceStream.ts";
export type { ServiceStream, StreamEnd, StreamRead, StreamResult, StreamWrite } from "./serviceStream.ts";
export { permissionQuestions } from "./permissionQuestions.ts";
export { deviceUses } from "./deviceUses.ts";
export type { DeviceUse } from "./deviceUses.ts";
export { folderAccessWords, isEveryFolder, type FolderAccessWords } from "./folderAccess.ts";
export { folderSaveWords, foldersBuildGets, grantedFolders, type BuildFolders, type FolderSave, type GrantedFolder, type GrantedFolders } from "./folderAnswers.ts";
export type { AskedFolder, AskedPermission, PermissionEnd, PermissionQuestion, PermissionQuestions, PermissionSaid } from "./permissionQuestions.ts";
export { accountsService } from "./accountsService.ts";
export type { AccountAddition, AccountChange, AccountEdit, AccountNotDone, AccountPrivacyEdit, AccountRefusal, AccountRemoval, AccountsService, RecoveryKeyOffer } from "./accountsService.ts";
export { answers, answersService } from "./answersService.ts";
export type { AnswersList } from "./answersList.ts";
export type {
  Answers, AnswerState, AnswersRead, AnswersRefusal, AnswersSave, AnswersService, AnswerWord, AnswerWordName, AppAnswers, FolderAnswer, FolderWordName,
} from "./answersService.ts";
export { chooseFolder, folderChooser } from "./folderChooser.ts";
export type { ChooseFolderOptions, ChooseFolderResult, ChosenPath, FolderChooser } from "./folderChooser.ts";
export { fileDialogFailure } from "./fileDialogFailure.ts";
export type { FileDialogFailure } from "./fileDialogFailure.ts";
export { takeAppNotices } from "./appNoticesService.ts";
export type { AppNotice, AppNoticeEntry, AppNoticesTaken, StoredNotices } from "./appNoticesService.ts";
export { catalogueOf, readCatalogueArt, readCatalogueText, readInstalledArt } from "./appsCatalogue.ts";
export type { Art, ArtSize, CatalogueOf, CataloguePicture, CatalogueReadStop, InstalledIconOf, InstalledPicture } from "./appsCatalogue.ts";
export { appsService, appsServiceError, installationsOf, readApp } from "./appsService.ts";
export { followAppChanges } from "./appChanges.ts";
export type { AppChanges } from "./appChanges.ts";
export type {
  AppAbout, AppBranch, AppCatalogue, AppExtra, AppGap, AppJob, AppJobs, AppPermission, AppPermissions, AppReading, AppReason, AppsServiceError, AppSource,
  CatalogueFetch, CatalogueRefresh, FoundApp, Given, GivenPermission, InstalledAccess, InstalledApp, OfferedFolder, InstalledApps, InstalledFolder, KeptApp, KeptBranch, OfferedApp, OpenBuild,
  RefusedPermission,
} from "./appsService.ts";
export { accounts, accountsAt } from "./accountsList.ts";
export type {
  Account, AccountAction, AccountEvent, AccountEventCount, AccountEventKind, AccountKeyboard, AccountList, AccountPerson, AccountPrivacy, AccountReading,
  Accounts, OwnAccount,
} from "./accountsList.ts";
export type { AccountPlace } from "./firstAccountOperation.ts";
export { network, networkAt } from "./network.ts";
export type {
  JoinResult, JoinTarget, NearbyEndReason, NearbyNetworks, NearbySource, Network, NetworkFailure, NetworkPlaces, NetworkResult,
  NotJoinedReason, RefusedReason, SavedNetwork, SeenNetwork, UnavailableReason,
} from "./network.ts";
export { isUnconnected } from "./networkState.ts";
export type {
  CableState, Internet, JoinedNetwork, JoiningNetwork, NetworkBars, NetworkConnection, NetworkName, NetworkSecurity, NetworkState, WifiState,
} from "./networkState.ts";
export { lookAtClock, onMinute } from "./minute.ts";
export { useNearbyNetworks } from "./useNearbyNetworks.ts";
export type { NearbyList } from "./useNearbyNetworks.ts";
export type { AppCopies, AppCopy } from "./appCopies.ts";
export { ownAppStartsKeeper } from "./appStarts.ts";

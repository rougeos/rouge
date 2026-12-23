// @rouge-kit/system: system values for a TSX app (D228; the study is
// docs/proposals/system-values.md, the helper kit/system/README.md).
export { mediaPositionAt, player, power, sound } from "./sources.ts";
export type {
  Battery, BatteryState, MediaPlayer, MediaPlayerAction, MediaPlayerState, MediaPlayerWrite, MediaPosition, SoundOutput, SoundOutputWrite,
  Source, SystemValue, WritableSource,
} from "./sources.ts";
export { useSystemValue } from "./useSystemValue.ts";
export { useSystemWrite } from "./useSystemWrite.ts";
export type { SystemRefusal, SystemWrite } from "./useSystemWrite.ts";
export { current, watch, write } from "./family.ts";
export type { WriteResult } from "./family.ts";

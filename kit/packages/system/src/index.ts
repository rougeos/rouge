// @rouge-kit/system: system values for a TSX app (D228; the study is
// docs/proposals/system-values.md, the helper kit/system/README.md).
export { power } from "./sources.ts";
export type { Battery, BatteryState, Source, SystemValue } from "./sources.ts";
export { useSystemValue } from "./useSystemValue.ts";
export { current, watch } from "./family.ts";

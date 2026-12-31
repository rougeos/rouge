// The states of the docking round held for pictures (T2905).
import { t } from "@rouge-kit/intl";
import type { Side } from "./halves-geometry.ts";
import type { WindowStart } from "./halvesWindow.tsx";

export type HeldId = "left" | "right" | "filled" | "moving";

const note: WindowStart = { id: "note", kind: "note", title: t`Trip Notes`, at: [520, 150], size: [520, 420] };
const files: WindowStart = { id: "files", kind: "files", title: t`Pictures`, at: [180, 330], size: [580, 390] };
const log: WindowStart = { id: "log", kind: "log", title: t`Build Log`, at: [860, 90], size: [460, 300] };

export const HELD: Record<HeldId, { readonly windows: readonly WindowStart[]; readonly target?: Side }> = {
  left: { windows: [log, files, { ...note, at: [8, 180] }], target: "left" },
  right: { windows: [log, files, { ...note, at: [912, 200] }], target: "right" },
  moving: { windows: [log, files, { ...note, midway: [4, 90, 620, 606] }] },
  filled: { windows: [log, { ...files, side: "right" }, { ...note, side: "left" }] },
};

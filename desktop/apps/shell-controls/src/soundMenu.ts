// The sound menu, the same under the bar's item and the column's tile (design/status-items.md,
// section 4.2): the volume, then the outputs and the inputs with a check on the one in use.
import { t } from "@rouge-kit/intl";
import type { MenuEntry } from "@rouge-kit/components";
import { soundDeviceName } from "@rouge-kit/system";
import { menuNote } from "./menuNote.ts";
import type { SoundRow } from "./soundModel.ts";
import type { SoundController } from "./useSound.ts";

//
// Constants.
//

/** The widest the sound menu gets, under the bar and under the tile: a device's name of some 40 letters
 *  is whole, and a longer one fades out. */
export const SOUND_MENU_MAX_WIDTH = 320;

//
// Functions.
//

const nameOf = (row: SoundRow) => soundDeviceName(row) ?? t`Unnamed Device`;

/** A heading and its devices. A row's value is its device's number: nothing of a name is in an id. */
function listOf(heading: string, kind: "output" | "input", rows: readonly SoundRow[], none: string): MenuEntry[] {
  return [
    { group: heading },
    ...(rows.length === 0 ? [menuNote(`no-${kind}`, none)] : []),
    ...rows.map((row): MenuEntry => ({ value: `${kind}:${row.id}`, label: nameOf(row), isChecked: row.isDefault, isDisabled: row.isGone })),
  ];
}

export function soundEntries(controller: SoundController): MenuEntry[] {
  const { state, level, outputs, inputs, failure, hasSettings, setLevel } = controller;
  if (state !== "there") {
    return [menuNote("unknown", t.string`Sound Status Not Available`)];
  }
  let notes: MenuEntry[] = [];
  if (failure) {
    const name = nameOf(failure);
    notes = [menuNote("failure", t.string`Couldn’t Switch to ${name}`)];
  }
  return [
    { group: t.string`Sound` },
    level === undefined ? menuNote("no-volume", t.string`No Volume Control`) : { value: "volume", label: t`Volume`, level, onLevel: setLevel },
    ...notes,
    { separator: true },
    ...listOf(t.string`Output`, "output", outputs, t.string`No Output Devices`),
    { separator: true },
    ...listOf(t.string`Input`, "input", inputs, t.string`No Input Devices`),
    ...(hasSettings ? [{ separator: true } as const, { value: "settings", label: t`Sound Settings…` }] : []),
  ];
}

export const soundPick = (controller: SoundController) => (value: string): void => {
  if (value === "settings") {
    controller.openSoundSettings();
    return;
  }
  const [kind, id] = value.split(":");
  const rows = kind === "output" ? controller.outputs : kind === "input" ? controller.inputs : [];
  const row = rows.find((one) => one.id === Number(id));
  if (row && !row.isDefault) {
    (kind === "output" ? controller.chooseOutput : controller.chooseInput)(row);
  }
};

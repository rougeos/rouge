// The row's apps from what the compositor says of them. An app outside a sandbox is told by what its
// window claims, so two may say the same, or nothing at all: each place has a key of its own, and one
// with no id has a name all the same.
import type { Text } from "@rouge-kit/intl";
import type { SwitcherState } from "@rouge-kit/shell-feed";
import type { AppIconFile, AppNames } from "@rouge-kit/system";

//
// Types.
//

export interface SwitchItem {
  /** The app's id; the second and later of the same id have their number after it. */
  readonly key: string;
  readonly name: Text;
  readonly icon: AppIconFile | undefined;
  readonly isStuck: boolean;
  readonly isAsking: boolean;
}

//
// Items.
//

export function switchItems(apps: SwitcherState["apps"], known: AppNames | undefined, unnamed: Text): SwitchItem[] {
  const before = new Map<string, number>();
  return apps.map(({ id, isStuck, isAsking }) => {
    const n = before.get(id) ?? 0;
    before.set(id, n + 1);
    // (No id holds a control character: the compositor takes them out.)
    const key = n ? `${id}\u0001${n}` : id;
    return { key, name: known?.names.get(id) || id || unnamed, icon: known?.icons.get(id), isStuck, isAsking };
  });
}

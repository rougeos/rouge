// What the desktop says of an app that is opening, does not answer or quit by a fault (T662;
// kit/docs/proposals/app-states.md): the words, and what its menu offers. The words are the dock
// round's (T780), so that the bar and the dock say the same.
import { t } from "@rouge-kit/intl";
import type { MenuEntry } from "@rouge-kit/components";
import type { NoticeSource } from "./notifications.ts";

//
// Types.
//

/** Opening, taking long to open, not answering, quit unexpectedly. */
export type AppState = "opening" | "late" | "stuck" | "ended";

/** An app with no window in front that the bar has something to say of. */
export interface AppInState {
  /** Its id, which is also how the prototype draws its icon. */
  readonly id: NoticeSource;
  readonly name: string;
  readonly state: AppState;
}

export type AppAction = "quit" | "open" | "dismiss";

//
// Functions.
//

/** The app's name with how it is doing. Plain text: a menu's group takes no other. */
export function appSays(name: string, state: AppState): string {
  switch (state) {
    case "opening": return t.string`${name} is opening`;
    case "late": return t.string`${name} is taking long to open`;
    case "stuck": return t.string`${name} is not answering`;
    case "ended": return t.string`${name} quit unexpectedly`;
  }
}

/** What the menu offers for one app; each value holds the action and the app's id. */
function actionsOf({ id, state }: AppInState): MenuEntry[] {
  return state === "ended"
    ? [{ value: `open:${id}`, label: t`Open` }, { value: `dismiss:${id}`, label: t`Dismiss` }]
    : [{ value: `quit:${id}`, label: t`Force Quit`, isDestructive: true }];
}

/** The menu of one app, or of several: each then has a line that says which app and what. */
export function appStateEntries(apps: readonly AppInState[]): MenuEntry[] {
  if (apps.length === 1) return actionsOf(apps[0]);
  return apps.flatMap((app, i): MenuEntry[] => {
    const { name, state } = app;
    return [
      ...(i > 0 ? [{ separator: true } as const] : []),
      { group: appSays(name, state) },
      ...actionsOf(app),
    ];
  });
}

/** The action and the app a menu's value stands for. */
export function appActionOf(value: string): { readonly action: AppAction; readonly id: string } {
  const [action, id] = value.split(":");
  return { action: action as AppAction, id };
}

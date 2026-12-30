// What the question about an app's own link is asked over (linkQuestionDialog.tsx;
// desktop/portal/docs/app-links.md). The names are the apps' own words.
import { t } from "@rouge-kit/intl";
import type { AppIconFile } from "@rouge-kit/system";
import { plain } from "./plainText.ts";

/** One of the apps that declare the kind of link. */
export interface LinkApp {
  readonly id: string;
  /** The app's own name; undefined where it has none that can be drawn: the id stands for it. */
  readonly name: string | undefined;
  readonly source: string;
  readonly icon: AppIconFile | undefined;
  /** The answer may be this one. */
  readonly canOpen: boolean;
}

/** What a screen reader is told of an app beside its name. */
export function heardOf({ id, name, source, canOpen }: LinkApp): string[] {
  const appId = plain(id);
  const appSource = plain(source);
  return [
    t.string`From ${appSource}.`,
    // (Where the id stands for the name it is said as the name.)
    ...(name === undefined ? [] : [t.string`Its ID is ${appId}.`]),
    ...(canOpen ? [] : [t.string`Can’t be opened from a link.`]),
  ];
}

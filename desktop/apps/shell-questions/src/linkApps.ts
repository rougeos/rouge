// What the question about an app's own link is asked over (linkQuestionDialog.tsx;
// desktop/portal/docs/app-links.md). The names are the apps' own words.
import type { AppIconFile } from "@rouge-kit/system";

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

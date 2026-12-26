// An app that does not answer (T662; kit/docs/proposals/app-states.md), as the bar's item and its
// window both say it.
import { t } from "@rouge-kit/intl";

/** Plain text: a menu's group takes no other. */
export function notAnswering(name: string): string {
  return t.string`${name} is not answering`;
}

// Who holds a disk that could not be ejected, as the dialog says it (T111, D88): the look's answer
// (kit-system, T113) and the disk service's other people, made into one.
import { cleaned, isolated, type AppIconFile } from "@rouge-kit/system";
import type { DiskHolders } from "@rouge-kit/system/disk-holders";
import { named } from "./plainText.ts";

//
// Types.
//

export interface DiskApp {
  readonly id: string;
  readonly name: string;
  readonly icon: AppIconFile | undefined;
}

export interface DiskUsers {
  /** Each app once. These can be shown and asked to quit. */
  readonly apps: readonly DiskApp[];
  /** Programs that are no app, by the names they give themselves. */
  readonly programs: readonly string[];
  readonly hasEnvironment: boolean;
  /** There may be more than those here: the look reached a limit, or it saw something that it could not
   *  name beside them. */
  readonly hasMore: boolean;
  /** Other people of this computer who use it too, by the names to show. */
  readonly people: readonly string[];
}

//
// Functions.
//

/** What holds the disk. `appOf` gives an installed app's name and icon; an app with none is called by
 *  its id. */
export function diskUsers(
  { holders, isNotWhole }: DiskHolders, people: readonly string[],
  appOf: (id: string) => { readonly name?: string; readonly icon?: AppIconFile },
): DiskUsers {
  const all = holders.map(({ who }) => who);
  const ids = [...new Set(all.flatMap((who) => ("app" in who ? [who.app] : [])))];
  const apps = ids.map((id) => {
    const { name, icon } = appOf(id);
    // (An id is no name: it is drawn whole.)
    return { id, name: name === undefined ? shown(id) : named(name), icon };
  });
  const programs = [...new Set(all.flatMap((who) => ("program" in who ? [named(who.program)] : [])))];
  const hasEnvironment = all.some((who) => !("app" in who) && "environment" in who);
  // With nothing named at all, the dialog says that it can't be told.
  const isNamed = apps.length + programs.length + people.length > 0 || hasEnvironment;
  const hasMore = isNamed && (isNotWhole || all.some((who) => "isNotKnown" in who));

  return { apps, programs, hasEnvironment, hasMore, people: people.map(shown) };
}

/** A name that whoever made or named a thing wrote, fit to stand in a sentence of ours. */
const shown = (name: string): string => isolated(cleaned(name));

// Who holds a disk that could not be ejected, as the dialog says it (T111, D88): the look's answer
// (kit-system, T113) and the disk service's other people, made into one.
import { t, type Text } from "@rouge-kit/intl";
import { cleaned, foreignName, isolated, type AppIconFile } from "@rouge-kit/system";
import type { DiskHolders } from "@rouge-kit/system/disk-holders";
import { diskName, DiskText, type Disk } from "@rouge-kit/system/disks";
import { asker } from "@rouge-kit/open-with/plain-text";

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
  /** Programs that are no app, by the names they give themselves; undefined for those of which nothing is seen. */
  readonly programs: readonly (string | undefined)[];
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
    return { id, name: asker(name, id).name, icon };
  });
  const programs = [...new Set(all.flatMap((who) => ("program" in who ? [foreignName(who.program)] : [])))];
  const hasEnvironment = all.some((who) => !("app" in who) && "environment" in who);
  // With nothing named at all, the dialog says that it can't be told.
  const isNamed = apps.length + programs.length + people.length > 0 || hasEnvironment;
  const hasMore = isNamed && (isNotWhole || all.some((who) => "isNotKnown" in who));

  return { apps, programs, hasEnvironment, hasMore, people: people.map(shown) };
}

/** Whether those who use it stand in a list: more than one, or a program that no sentence of ours can name. */
export function isListed({ apps, programs, hasEnvironment, people }: DiskUsers): boolean {
  return apps.length + programs.length + people.length + (hasEnvironment ? 1 : 0) > 1 || programs.includes(undefined);
}

/** A program's row. */
export function programLabel(name: string | undefined): Text {
  return name === undefined ? t`A program with no name` : t`A program that calls itself “${name}”`;
}

/** The disk's name as a sentence has it: whoever named it wrote it, so it is drawn as every foreign name in a
 *  question; one of which nothing is seen is a disk with no name. */
export function diskSaid(disk: Pick<Disk, "name" | "kind" | "size" | "number">): Text {
  const written = disk.name;
  const said = written && foreignName(written.text);
  return diskName({ ...disk, name: written && said !== undefined ? new DiskText(said, written.isExact) : undefined });
}

/** A name that whoever made or named a thing wrote, fit to stand in a sentence of ours. */
const shown = (name: string): string => isolated(cleaned(name));

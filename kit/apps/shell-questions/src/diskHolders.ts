// Who holds a disk that could not be ejected, as the dialog says it (T111, D88). The answer is that of
// the base's look (the crate rouge-who, T113), and the other people are the disk service's `held_by`.
// Until the crate is in the helper, its form is a stand-in here.
import { cleaned, isolated, type AppIconFile } from "@rouge-kit/system";

//
// Types.
//

export interface Holder {
  readonly who:
    | { readonly app: string; readonly environment?: string }
    | { readonly environment: string }
    /** A program that is no app, by the name it gives itself. */
    | { readonly program: string }
    | { readonly isNotKnown: true };
  /** `given`: it was handed a file there and still runs, with nothing seen open. It refuses no eject. */
  readonly how: "open" | "given";
}

export interface Holders {
  readonly holders: readonly Holder[];
  /** The look reached a limit: there may be more than these. */
  readonly isNotWhole: boolean;
}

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

/** What holds the disk, from the look's answer and the disk service's other people. `appOf` gives an
 *  installed app's name and icon; an app with none is called by its id. */
export function diskUsers(
  { holders, isNotWhole }: Holders, people: readonly string[],
  appOf: (id: string) => { readonly name?: string; readonly icon?: AppIconFile },
): DiskUsers {
  const open = holders.filter(({ how }) => how === "open").map(({ who }) => who);
  const ids = [...new Set(open.flatMap((who) => ("app" in who ? [who.app] : [])))];
  const apps = ids.map((id) => {
    const { name, icon } = appOf(id);
    return { id, name: shown(name ?? id), icon };
  });
  const programs = [...new Set(open.flatMap((who) => ("program" in who ? [shown(who.program)] : [])))];
  const hasEnvironment = open.some((who) => !("app" in who) && "environment" in who);
  const hasUnknown = open.some((who) => "isNotKnown" in who);
  // With nothing named at all, the dialog says that it can't be told.
  const isNamed = apps.length + programs.length + people.length > 0 || hasEnvironment;

  return { apps, programs, hasEnvironment, hasMore: isNamed && (isNotWhole || hasUnknown), people: people.map(shown) };
}

/** A name that whoever made or named a thing wrote, fit to stand in a sentence of ours. */
const shown = (name: string): string => isolated(cleaned(name));

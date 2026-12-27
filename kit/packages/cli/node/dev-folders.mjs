// The folders of an app started in dev mode (T894). An installed app is given its own by the
// system, ~/apps/<id>/{data,cache} (D513); nothing gives a checkout any, so appFolders()
// (packages/system) would answer that the app has none, and an app that then used the installed
// one's would write into its database. So the dev launcher makes two for the development id:
//
//   <the person's data folder>/<id>.Devel/data      (~/.local/share, or XDG_DATA_HOME)
//   <the person's cache folder>/<id>.Devel/cache    (~/.cache, or XDG_CACHE_HOME)
//
// and `reserved` beside `data`, named in ROUGE_RESERVED_DIR, so that `LiveDb.openState` opens. It is
// an ordinary folder: no room is promised in it.
//
// Not in ~/apps: that is the system's to make and to keep (its records, what history leaves out).
//
// The app then finds them as an installed one does, in XDG_DATA_HOME and XDG_CACHE_HOME. The
// session's own values go beside them, as the system gives them to an app (T756): under
// HOST_XDG_*, empty where the session has none, for the opener to give back to an app opened from
// this one; and the person's data folder first in XDG_DATA_DIRS, for the fonts and the handlers
// they added.
import { mkdirSync } from "node:fs";
import { basename, dirname, isAbsolute, join } from "node:path";

const FOLDERS = [
  { name: "data", variable: "XDG_DATA_HOME", usual: [".local", "share"] },
  { name: "cache", variable: "XDG_CACHE_HOME", usual: [".cache"] },
];

/**
 * Makes the development app `id`'s folders and names them in `env`. A variable that names a folder
 * of this app's already is left as it is: a check gives its own. One folder that cannot be made is
 * said in a line and left out, as on the system: the app goes on without it.
 *
 * On a Mac nothing is put in the home folder: only a data or cache folder that `env` names is used.
 */
export function giveDevFolders(env, { id, home, platform = process.platform }) {
  for (const { name, variable, usual } of FOLDERS) {
    const given = env[variable];
    if (given && basename(given) === name && basename(dirname(given)) === id) continue;
    // Started from an app that has folders of its own, a terminal say: the session's are beside them.
    const sessions = env[`HOST_${variable}`] ?? given;
    // A relative path is no path, by the base directory rules.
    const shared = sessions && isAbsolute(sessions) ? sessions : platform === "darwin" ? undefined : join(home, ...usual);
    if (shared === undefined) continue;
    const own = join(shared, id, name);
    try {
      mkdirSync(own, { recursive: true, mode: 0o700 });
    } catch (e) {
      process.stderr.write(`kit-react dev: the app has no ${name} folder of its own: ${e.message}\n`);
      continue;
    }
    env[variable] = own;
    env[`HOST_${variable}`] = sessions ?? "";
    if (name === "data") {
      const rest = (env.XDG_DATA_DIRS || "/usr/local/share:/usr/share").split(":").filter((dir) => dir !== shared);
      env.XDG_DATA_DIRS = [shared, ...rest].join(":");
      // One of this app's, given by a check, is left as it is.
      if (basename(dirname(env.ROUGE_RESERVED_DIR ?? "")) !== id) {
        env.ROUGE_RESERVED_DIR = join(shared, id, "reserved");
        mkdirSync(env.ROUGE_RESERVED_DIR, { recursive: true, mode: 0o700 });
      }
    }
  }
}

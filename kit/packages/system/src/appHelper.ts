// The one compiled program an app may carry (kit.helper in its package.json, T2067). The launcher finds
// it from the declaration, in a package and in a checkout, and passes its path. How it must be started,
// and what it must do first, is in docs/app-helper.md.

/** The path of the app's helper. Undefined where there is none: the app declares none, or nobody has
 *  built it in this checkout. The app works without it. */
export function appHelper(): string | undefined {
  return process.env.KIT_APP_HELPER;
}

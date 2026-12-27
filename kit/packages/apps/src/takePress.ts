import { loadHost, type NativePress } from "@rouge-kit/react/platform";

/** A press of the person's, kept by {@link takePress}. Opaque: it is only handed to `options.press`. */
export type Press = NativePress;

/**
 * Takes the person's press, to open or start something with it later: after a check that takes a while,
 * say. What is opened with it (`openFile(path, { press })`) comes forward with the keyboard only if the
 * person has pressed and typed nothing since, and within 10 seconds of the press; else it opens behind,
 * or asks for attention. It never takes the keyboard from what the person went on to do.
 *
 * **Call it first thing in the press's handler**, before any `await`: called later, it takes whatever
 * was pressed last by then. A call that opens at once needs none.
 *
 * It serves once. A press taken in a piece of the shell (`<ShellSurface>`) names no app, so the desktop
 * shows none as opening for it: the shell opens at once and does not need this.
 */
export function takePress(): Press {
  const press = loadHost().takePress?.();
  if (!press) {
    throw new Error("the native module is older than @rouge-kit/apps; build it again");
  }
  return press;
}

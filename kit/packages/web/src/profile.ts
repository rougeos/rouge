// Where a page keeps its cookies and site data (docs/web-view.md, "Profiles"). Two profiles share nothing: no
// cookie, local storage, indexed database, cache or service worker.
import { loadHost } from "@rouge-kit/react/platform";

export interface WebProfile {
  /** What the engine knows it by: its name, or `:` and a number for a private one. */
  readonly id: string;
}

/** As the native side judges it (`Profile::parse`, crates/web/src/line/message.rs). */
const NAME = /^[a-z0-9][a-z0-9_-]{0,63}$/;

/** A profile that the app keeps under `name`, in its own data: there again after a restart. */
export const profile = (name: string): WebProfile => {
  if (!NAME.test(name)) {
    throw new TypeError("a web profile's name is 1 to 64 of a-z, 0-9, - and _, and begins with a letter or a digit");
  }
  return { id: name };
};

/** A new private profile: in memory only, shared by the pages that are given this one object, and gone with the
 *  last of them. Make it once, not at each render. */
export const privateProfile = (): WebProfile => ({ id: `:${(loadHost() as unknown as { webPrivateProfile(): number }).webPrivateProfile()}` });

/** A page of Settings that an app may open, and what on it. */
export interface SettingsPage {
  /** `apps.defaults`: Default Apps. `battery`: Battery. `sound`: Sound. `wifi`: Wi-Fi.
   *  `bluetooth`: Bluetooth. `keyboard`: Keyboard. `storage`: Storage. `account`: Account, where
   *  Developer Mode is. `environments`: Environments, the development
   *  environments. Settings does not have each of them yet. */
  readonly page: "apps.defaults" | "battery" | "sound" | "wifi" | "bluetooth" | "keyboard" | "storage" | "account" | "environments";
  /** The kind whose default app it is about, a MIME type: `application/pdf`; `x-scheme-handler/https`
   *  for the browser, `x-scheme-handler/mailto` for mail. None: the page as a whole. */
  readonly kind?: string;
}

/** One app's own settings, which the desktop alone asks Settings for (D578; `openOwnSettings`): no link
 *  of an app's names this page. */
export interface AppSettingsPage {
  readonly page: "apps";
  /** The app's id. Whether it is installed and has settings is for Settings to look up. */
  readonly app: string;
  /** The row of the page to go to, as the app's description of its settings names it. */
  readonly row?: string;
}

/** An app's id as one can be installed (os/services/apps/src/wire.rs, is_app_id; the desktop's portal
 *  has the same): three parts or more, none starting with a digit, a hyphen only in the last. And a
 *  row's name. */
const APP = /^(?=.{1,255}$)(?:[A-Za-z_][A-Za-z0-9_]*\.){2,}[A-Za-z_-][A-Za-z0-9_-]*$/;
const ROW = /^[a-z][a-z0-9-]{0,63}$/;

/** The pages an app may name (crates/core/src/apps.rs, SETTINGS_PAGES, has the same). */
export const PAGES: readonly string[] = ["apps.defaults", "battery", "sound", "wifi", "bluetooth", "keyboard", "storage", "account", "environments"] satisfies readonly SettingsPage["page"][];

/**
 * The pages that Settings has now. The desktop's menus offer a row only for one of these, so that no
 * row opens a wrong page. Whoever brings a page to Settings adds its name here in the same commit.
 */
export const BUILT_SETTINGS_PAGES = ["battery", "sound", "wifi", "bluetooth", "keyboard", "account", "environments"] as const satisfies readonly SettingsPage["page"][];

/** A kind as RFC 6838 names them: two parts, each a letter or a digit, then at most 126 of these. */
const KIND = /^[A-Za-z0-9][A-Za-z0-9!#$&^_.+-]{0,126}\/[A-Za-z0-9][A-Za-z0-9!#$&^_.+-]{0,126}$/;

/** The scheme of these links, as a kind: Settings opens them, always, so it has no default to choose. */
const OWN_KIND = "x-scheme-handler/rouge-settings";

const isKind = (kind: string) => KIND.test(kind) && kind.toLowerCase() !== OWN_KIND;

/** The longest link that Settings is given (crates/core/src/launch.rs, MAX_LINK_BYTES). */
const MAX_LINK_LENGTH = 512;

/** The link to `to`. Throws for a page or a kind that is none, a mistake in the caller's code. */
export function settingsLink({ page, kind }: SettingsPage): string {
  if (!PAGES.includes(page)) {
    throw new TypeError("expected a page of Settings that an app may open");
  }
  if (kind !== undefined && !isKind(kind)) {
    throw new TypeError("expected a kind of file as a MIME type");
  }
  const link = `rouge-settings:${page}${kind === undefined ? "" : `?kind=${encodeURIComponent(kind).replace("%2F", "/")}`}`;
  if (link.length > MAX_LINK_LENGTH) {
    throw new TypeError("the kind of file is too long for a link");
  }
  return link;
}

/**
 * For Settings: what a link asks to see. None for a page that Settings has no link to, whatever the
 * link says. A kind or a row that is not well formed is left out, and the page stands.
 *
 * The link is text that anybody may have written: never show it. A kind of this answer is well formed
 * and no more; whether this computer has it is for Settings to look up.
 */
export function readSettingsLink(link: string): SettingsPage | AppSettingsPage | undefined {
  if (link.length > MAX_LINK_LENGTH) {
    return undefined;
  }
  const [, page, query] = /^rouge-settings:([^?#]*)(?:\?([^#]*))?/i.exec(link) ?? [];
  const word = (name: string) => decoded(query?.split("&").find((part) => part.startsWith(`${name}=`))?.slice(name.length + 1));
  if (page === "apps") {
    const app = word("app");
    const row = word("row");
    return app !== undefined && APP.test(app) ? { page, app, ...(row !== undefined && ROW.test(row) ? { row } : {}) } : undefined;
  }
  if (page === undefined || !PAGES.includes(page)) {
    return undefined;
  }
  const kind = word("kind");
  return { page: page as SettingsPage["page"], ...(kind !== undefined && isKind(kind) ? { kind } : {}) };
}

function decoded(text: string | undefined): string | undefined {
  try {
    return text === undefined ? undefined : decodeURIComponent(text);
  } catch {
    return undefined;
  }
}

// What was typed in the address field, as a page: an address opens, and other words are searched for.
// A made-up one for the sample: the app's own rules, with what is never sent out, are T3234's.
import { globe, search } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { Page } from "./types.ts";

//
// Functions.
//

export function typedPage(text: string): Page {
  const typed = text.trim();
  const bare = typed.replace(/^https?:\/\//i, "").replace(/\/$/, "");
  const isAddress = !/\s/.test(bare) && (bare !== typed || /^(localhost|[^/]+\.[^/.]{2,})(:\d+)?(\/|$)/i.test(bare));
  return isAddress
    ? { kind: "site", title: bare.replace(/\/.*/, ""), section: t.string`Page`, address: bare, introduction: "", icon: globe, scene: "fog" }
    : {
      kind: "search", title: typed, section: t.string`Search`, address: `google.com/search?q=${encodeURIComponent(typed).replace(/%20/g, "+")}`,
      introduction: "", icon: search, scene: "fog",
    };
}

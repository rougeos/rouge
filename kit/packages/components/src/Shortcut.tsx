// A command's key binding (components.md, section 5): as text, in the platform's notation, or as
// key caps. A shortcut is written portably: "Mod+Shift+K", "Ctrl+Alt+Delete", "Mod+K Mod+S" (two
// strokes). Mod is Command on macOS and Ctrl elsewhere.
import { Fragment } from "react";

import { formatShortcut, shortcutKeys, currentPlatform, type Platform } from "./shortcut-notation.ts";
export { formatShortcut, shortcutKeys, currentPlatform, type Platform };

export interface ShortcutProps {
  shortcut: string;
  /** `text` (menus) or `caps` (tooltips). Default: caps. */
  form?: "text" | "caps";
  platform?: Platform;
}

/** A shortcut as key caps or text. The caps are hidden from assistive technology; the group carries the formatted shortcut. */
export function Shortcut({ shortcut, form = "caps", platform = currentPlatform() }: ShortcutProps) {
  const label = formatShortcut(shortcut, platform);
  if (form === "text") return <text className="text-xs text-secondary" aria-label={label}>{label}</text>;
  const strokes = shortcutKeys(shortcut, platform);
  return (
    <view className="flex flex-row items-center gap-1" role="group" aria-label={label}>
      {strokes.map((keys, i) => (
        <Fragment key={i}>
          <view className="flex flex-row items-center gap-0.5">
            {keys.map((k, j) => (
              <view key={j} className="flex items-center justify-center h-4 min-w-4 px-1 rounded-md corner-continuous bg-fill-2" role="none">
                <text className="text-xs font-medium leading-none text-secondary">{k}</text>
              </view>
            ))}
          </view>
        </Fragment>
      ))}
    </view>
  );
}

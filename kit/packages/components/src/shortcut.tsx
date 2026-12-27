// A command's key binding (components.md, section 5): as text, in the platform's notation, or as
// key caps. A shortcut is written portably: "Mod+Shift+K", "Ctrl+Alt+Delete", "Mod+K Mod+S" (two
// strokes). Mod is Command on macOS and Ctrl elsewhere. The notation itself is the commands
// package's (notation.ts), the one the shortcut table is written in.
import type { FC } from "react";
import { useIsCommandLogo } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { currentPlatform, formatShortcut, shortcutKeys, type Platform } from "@rouge-kit/commands";

//
// Props.
//

export interface ShortcutProps {
  readonly shortcut: string;
  /** `text` (menus) or `caps` (tooltips). Default: caps. */
  readonly form?: "text" | "caps";
  readonly platform?: Platform;
}

//
// Style.
//

const Notation = tiwi.text`
  text-xs
  text-secondary
`;

const Layout = tiwi.view`
  flex
  flex-row
  items-center
  gap-1
`;

const Stroke = tiwi.view`
  flex
  flex-row
  items-center
  gap-0.5
`;

const Cap = tiwi.view`
  flex
  items-center
  justify-center
  h-4
  min-w-4
  px-1
  rounded
  corner-continuous
  bg-fill-2
`;

const CapLabel = tiwi.text`
  text-xs
  font-medium
  leading-none
  text-secondary
`;

//
// Component.
//

/** A shortcut as key caps or text. The caps are hidden from assistive technology; the group carries the formatted shortcut. */
export const Shortcut: FC<ShortcutProps> = props => {
  const { shortcut, form = "caps", platform: fixedPlatform } = props;
  useIsCommandLogo();
  const platform = fixedPlatform ?? currentPlatform();
  const label = formatShortcut(shortcut, platform);

  if (form === "text") {
    return <Notation aria-label={label}>{label}</Notation>;
  }
  return (
    <Layout role="group" aria-label={label}>
      {shortcutKeys(shortcut, platform).map((keys, i) => (
        <Stroke key={i}>
          {keys.map((key, j) => (
            <Cap key={j} role="none">
              <CapLabel>{key}</CapLabel>
            </Cap>
          ))}
        </Stroke>
      ))}
    </Layout>
  );
};

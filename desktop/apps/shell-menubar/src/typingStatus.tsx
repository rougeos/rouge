// The item of how the person types (T1922; design/status-items.md, section 4.6): the letters of the
// way that is on, and a menu of all of them with a check on it. Nothing for a person who has one.
import type { FC } from "react";
import { Menu, type MenuEntry } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { menuNote } from "@rouge-kit/shell-controls/menuNote";
import { useSettingsRow } from "@rouge-kit/shell-controls/useSettingsRow";
import { StatusItem } from "./statusItem.tsx";
import { useAppName } from "./useAppName.ts";
import { useFocusedApp } from "./useFocusedApp.ts";
import { useTyping, type TypingMethod, type TypingState } from "./useTyping.ts";

//
// Props.
//

interface TypingStatusProps {
  /** Previews only: the menu open. */
  readonly isMenuInitiallyOpen?: boolean;
}

//
// Functions.
//

/** What the bar shows of one, and its name in the menu. A layout is known by its code: a language is
 *  not a country, so there is no flag. */
function wordsOf(method: TypingMethod) {
  if ("layout" in method) {
    return { letters: method.layout.slice(0, 3).toUpperCase(), name: method.name };
  }
  switch (method.typing) {
    case "korean":
      return { letters: "한", name: t.string`Korean` };
    case "pinyin":
      return { letters: "拼", name: t.string`Pinyin` };
    default:
      return { letters: "?", name: method.typing };
  }
}

/** The letters of the one that is on. Two layouts of one code ("us", and its Dvorak) have their number behind it. */
function lettersOf(typing: TypingState): string {
  const { letters } = wordsOf(typing.methods[typing.on]);
  const alike = typing.methods.filter(method => wordsOf(method).letters === letters);
  return alike.length === 1 ? letters : letters + String.fromCodePoint(0x2081 + alike.indexOf(typing.methods[typing.on]));
}

//
// Component.
//

export const TypingStatus: FC<TypingStatusProps> = props => {
  const { isMenuInitiallyOpen } = props;
  const { typing, choose } = useTyping();
  const settings = useSettingsRow("keyboard");
  const { app } = useFocusedApp();
  const { name: appName } = useAppName(app?.appId);
  if (typing === undefined) {
    return undefined;
  }
  const { name } = wordsOf(typing.methods[typing.on]);
  // (Nothing is said of a password: it is asked for in every language alike.)
  const notes: MenuEntry[] = typing.plain === "app" && appName !== undefined ? [menuNote("plain", t.string`${appName} Can’t Take ${name}`), { separator: true }] : [];
  const label = t`Keyboard, ${name}`;
  const entries: MenuEntry[] = [
    ...notes,
    ...typing.methods.map((method, at): MenuEntry => ({ value: String(at), label: wordsOf(method).name, isChecked: at === typing.on })),
    ...(settings.isOffered ? [{ separator: true } as const, { value: "settings", label: t`Keyboard Settings…` }] : []),
  ];

  return (
    <Menu
      label={label}
      entries={entries}
      align="end"
      isInitiallyOpen={isMenuInitiallyOpen}
      testID="menu-bar-typing"
      anchor="menu-bar-typing-shape"
      trigger={<StatusItem label={label} icon={lettersOf(typing)} isFaint={typing.plain !== undefined} testID="menu-bar-typing-item" />}
      onAction={(value) => value === "settings" ? settings.open() : choose(typing.methods[Number(value)])}
    />
  );
};

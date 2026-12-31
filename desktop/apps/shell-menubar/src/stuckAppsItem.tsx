// The bar's button for the apps that do not answer (T662): their icons side by side, the one in front first,
// there only while one does not answer (the owner, 2026-12-26: "I would only do it when not answering, and only
// the icons, not text"; 2026-12-27: "Two icons side by side, one button with a dropdown with sections."). Its
// menu has a section for each: which app it is, and Force Quit.
//
// While the menu is open nothing in it changes its place: an app that answers again or ends keeps its section,
// with Force Quit disabled, until the menu closes. A section that left would put the next app's Force Quit
// under the pointer.
import { useEffect, useState, type FC } from "react";
import { AppIcon, Menu, type MenuEntry } from "@rouge-kit/components";
import { languageTag, t, useLocale } from "@rouge-kit/intl";
import { BarItem } from "./barItem.tsx";
import { useStuckApps, type StuckApp } from "./useStuckApps.ts";

//
// Types.
//

/** An app's section in the menu. */
interface Section extends StuckApp {
  /** It answers again, or has ended, since the menu opened. */
  readonly isGone: boolean;
}

//
// Props.
//

interface StuckAppsItemProps {
  /** Previews only: its menu is open. */
  readonly isMenuInitiallyOpen?: boolean;
  readonly testID: string;
}

//
// Entries.
//

/** The label of an app's Force Quit: it ends a whole program, so of an entry of a package that has several it
 *  says which. */
const forceQuitLabel = ({ packageName }: StuckApp) => (packageName === undefined ? t`Force Quit` : t`Force Quit ${packageName}`);

/** A section for each app: which one it is, and how to end it. */
const entriesOf = (sections: readonly Section[]): MenuEntry[] =>
  sections.flatMap((app, i): MenuEntry[] => [
    ...(i > 0 ? [{ separator: true } as const] : []),
    { group: t.string`${app.name} is not answering` },
    // Gone, the heading is no longer true: a screen reader is told the name alone.
    { value: app.key, label: forceQuitLabel(app), isDestructive: true, isDisabled: app.isGone, description: app.isGone ? app.name : undefined },
  ]);

//
// Component.
//

export const StuckAppsItem: FC<StuckAppsItemProps> = props => {
  const { isMenuInitiallyOpen, testID } = props;
  const { apps, onForceQuit } = useStuckApps();
  const { language } = useLocale();
  /** The sections as they were when the menu opened, and those that came since; undefined while it is shut. */
  const [opened, setOpened] = useState<readonly StuckApp[] | undefined>(undefined);
  const came = opened === undefined ? [] : apps.filter(app => !opened.some(({ key }) => key === app.key));
  const sections: Section[] = [
    ...(opened ?? []).map(app => {
      const now = apps.find(({ key }) => key === app.key);
      return { ...(now ?? app), isGone: now === undefined };
    }),
    ...(opened === undefined ? apps : came).map(app => ({ ...app, isGone: false })),
  ];

  // With no app left the button is gone, and its menu with it; one that comes later has its place kept too.
  useEffect(() => {
    if (opened !== undefined && (apps.length === 0 || came.length > 0)) {
      setOpened(apps.length === 0 ? undefined : [...opened, ...came]);
    }
  }, [apps.length, came.length]);

  const [first] = apps;
  if (first === undefined) {
    return undefined;
  }
  const names = new Intl.ListFormat(languageTag(language)).format(apps.map(({ name }) => name));
  const says = apps.length === 1 ? t`${first.name} is not answering` : t`${names} are not answering`;

  return (
    <Menu
      label={says}
      entries={entriesOf(sections)}
      align="end"
      isInitiallyOpen={isMenuInitiallyOpen}
      testID={testID}
      anchor={`${testID}-shape`}
      trigger={
        <BarItem look="apps" label={says} testID={`${testID}-item`}>
          {apps.map(app => <AppIcon key={app.key} icon={app.icon} size={16} />)}
        </BarItem>
      }
      onAction={onForceQuit}
      onOpenChange={isOpen => setOpened(isOpen ? apps : undefined)}
    />
  );
};

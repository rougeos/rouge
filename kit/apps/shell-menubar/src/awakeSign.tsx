// The sign that an app keeps the screen on, before the status items (T868, D241; the owner,
// 2026-12-23: "The menu bar shows which app does it, with a way to stop it."). Nothing while no app
// asks. A press opens its menu: the apps by name, and how to stop one or allow it again.
//
// The cup is the Control Center's Keep Awake (T193). It is faint once every app that asks was
// stopped: nothing keeps the screen on then, and the menu is where one is allowed again.
//
// In a design round: `look` and `menu` are the choices put to the owner, and go with the answer.
import type { FC } from "react";
import { coffee } from "@rouge-kit/icons";
import { Icon, Menu, Pressable, type MenuEntry } from "@rouge-kit/components";
import { plural, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { useAwakeApps, type AwakeApp } from "./useAwakeApps.ts";

//
// Types.
//

/** The cup alone, or with the app's name beside it (their number, when there are several). */
export type AwakeLook = "icon" | "name";

/** The apps as rows with a check mark, or a line and an action for each. */
export type AwakeMenu = "checks" | "words";

//
// Props.
//

interface AwakeSignProps {
  readonly look: AwakeLook;
  readonly menu: AwakeMenu;
  /** Previews only: its menu is open. */
  readonly isInitiallyOpen?: boolean;
  readonly testID?: string;
}

//
// Style.
//

// As a menu's title on the black bar in the Desktop prototype. Its sides are taken back from the
// row's gap, so that the cup stands as far from the battery as the other icons from each other.
const SignBox = tiwi(Pressable)`
  flex
  flex-row
  items-center
  h-6
  -mx-1.5
  px-1.5
  gap-1.5
  rounded-md
  corner-continuous
  active:bg-white/12
  open:bg-white/12

  ${{
    ink: {
      on: "text-white/90",
      faint: "text-white/40",
    },
  }}
`;

const Name = tiwi.text`
  text-xs
`;

//
// Entries.
//

const STOP_ALL = "stop-all";

/** One row an app, checked while it keeps the screen on: a press stops it, or allows it again. */
function checkEntries(apps: readonly AwakeApp[]): MenuEntry[] {
  return [
    { group: t.string`Keep the Screen On` },
    ...apps.map(({ id, name, isStopped }) => ({ value: id, label: name, isChecked: !isStopped })),
    { separator: true },
    { value: STOP_ALL, label: t`Let the Screen Turn Off`, isDisabled: apps.every(app => app.isStopped) },
  ];
}

/** A line that says what each app does, and one action under it. */
function wordEntries(apps: readonly AwakeApp[]): MenuEntry[] {
  return apps.flatMap(({ id, name, isStopped }, i): MenuEntry[] => {
    const stop = apps.length === 1 ? t`Let the Screen Turn Off` : t`Don't Allow`;

    return [
      ...(i > 0 ? [{ separator: true } as const] : []),
      { group: isStopped ? t.string`${name} no longer keeps the screen on` : t.string`${name} keeps the screen on` },
      { value: id, label: isStopped ? t`Allow Again` : stop },
    ];
  });
}

//
// Component.
//

export const AwakeSign: FC<AwakeSignProps> = props => {
  const { look, menu, isInitiallyOpen, testID = "menu-bar-awake" } = props;
  const { apps, stop, allow } = useAwakeApps();

  if (apps.length === 0) return undefined;

  const holding = apps.filter(app => !app.isStopped);
  const [first] = holding;
  const count = holding.length;

  const says = first === undefined ? t`No app keeps the screen on`
    : count > 1 ? t`${plural(count, { one: "# app keeps", other: "# apps keep" })} the screen on`
    : t`${first.name} keeps the screen on`;

  const pick = (value: string) => {
    if (value === STOP_ALL) holding.forEach(app => stop(app.id));
    else if (holding.some(app => app.id === value)) stop(value);
    else allow(value);
  };

  return (
    <Menu
      label={says}
      entries={menu === "checks" ? checkEntries(apps) : wordEntries(apps)}
      isInitiallyOpen={isInitiallyOpen}
      testID={testID}
      trigger={
        <SignBox label={says} $ink={first === undefined ? "faint" : "on"}>
          <Icon icon={coffee} />
          {look === "name" && first !== undefined
            ? <Name>{count > 1 ? t`${plural(count, { one: "# app", other: "# apps" })}` : first.name}</Name>
            : undefined}
        </SignBox>
      }
      onAction={pick}
    />
  );
};

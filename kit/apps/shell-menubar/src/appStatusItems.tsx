// The icons of apps in the bar (T2301), at the start of its end group: they come and go, and the system's
// own items beside them stay where they are.
import { useState, type FC } from "react";
import { AppStatusItem } from "./appStatusItem.tsx";
import { AppStatusRest } from "./appStatusRest.tsx";
import { useAppStatusIcons } from "./useAppStatusIcons.ts";

/** The most that are drawn. The others are in the menu of the item before them. */
const MOST = 8;

//
// Component.
//

export const AppStatusItems: FC = () => {
  const { icons } = useAppStatusIcons();
  // The one last picked from the others' menu: it stands first, whatever comes after it.
  const [picked, setPicked] = useState<number>();
  const inOrder = [...icons.filter((icon) => icon.id === picked), ...icons.filter((icon) => icon.id !== picked)];
  const rest = inOrder.slice(MOST);

  return (
    <>
      {rest.length > 0 ? <AppStatusRest icons={rest} onPick={setPicked} /> : undefined}
      {inOrder.slice(0, MOST).map((icon) => <AppStatusItem key={icon.id} icon={icon} testID={`menu-bar-app-${icon.id}`} />)}
    </>
  );
};

// The icons of apps in the bar (T2301), at the start of its end group: they come and go, and the system's
// own items beside them stay where they are.
import type { FC } from "react";
import { AppStatusItem } from "./appStatusItem.tsx";
import { useAppStatusIcons } from "./useAppStatusIcons.ts";

/** The most that are drawn. */
const MOST = 8;

//
// Component.
//

export const AppStatusItems: FC = () => {
  const { icons } = useAppStatusIcons();
  return icons.slice(0, MOST).map((icon) => <AppStatusItem key={icon.id} icon={icon} testID={`menu-bar-app-${icon.id}`} />);
};

// The icon of an app that asked for one in the bar, on a tile that the bar draws: the system's own items
// have none, so an app is seen to be one whatever its picture shows, and is there even with a picture
// that cannot be seen. A press opens its menu.
import { useContext, type FC } from "react";
import { AppIcon, appMenuRowOf, Menu } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { AppStatusDot } from "./appStatusDot.tsx";
import { BarIconTrialContext } from "./barIconTrial.ts";
import { BarItem } from "./barItem.tsx";
import { appStatusMenu } from "./appStatusMenu.ts";
import type { AppStatusIcon } from "./useAppStatusIcons.ts";
import { useAppStatusMenu } from "./useAppStatusMenu.ts";

//
// Props.
//

interface AppStatusItemProps {
  readonly icon: AppStatusIcon;
  /** Previews only: the menu open. */
  readonly isMenuInitiallyOpen?: boolean;
  readonly testID: string;
}

//
// Style.
//

const Picture = tiwi(Image)`
  w-4
  h-4
`;

//
// Component.
//

export const AppStatusItem: FC<AppStatusItemProps> = props => {
  const { icon, isMenuInitiallyOpen, testID } = props;
  const { id, appId, name, appIcon, picture, title, wantsAttention } = icon;
  const controller = useAppStatusMenu(appId, name, id);
  const { isReady, onMenuOpenChange, open, quit, forceQuit, press } = controller;
  // Preview only (T2979).
  const side = useContext(BarIconTrialContext);
  const description = !wantsAttention ? title : title ? t`${title}, wants attention` : t`Wants attention`;

  const onAction = (value: string) => {
    switch (value) {
      case "open":
        return open();
      case "quit":
        return quit();
      case "quitByForce":
        return forceQuit();
    }
    const row = appMenuRowOf(value);
    if (row !== undefined) {
      press(row);
    }
  };

  return (
    <Menu
      label={name}
      entries={appStatusMenu(name, controller)}
      align="end"
      isReady={isReady}
      isInitiallyOpen={isMenuInitiallyOpen}
      testID={testID}
      anchor={`${testID}-shape`}
      trigger={
        <BarItem look="tile" label={name} description={description} testID={`${testID}-item`}>
          {picture ? <Picture source={{ pixels: picture }} isDecorative style={side === undefined ? undefined : { w: side, h: side }} /> : <AppIcon icon={appIcon} size={side ?? 16} />}
          {wantsAttention ? <AppStatusDot /> : undefined}
        </BarItem>
      }
      onAction={onAction}
      onOpenChange={onMenuOpenChange}
    />
  );
};

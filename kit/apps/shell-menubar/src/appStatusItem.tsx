// The icon of an app that asked for one in the bar, on a tile that the bar draws: the system's own items
// have none, so an app is seen to be one whatever its picture shows, and is there even with a picture
// that cannot be seen. A press opens its menu.
import type { FC } from "react";
import { AppIcon, Menu, Pressable } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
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

const ItemBox = tiwi(Pressable)`
  relative
  flex
  flex-row
  items-center
  justify-center
  w-[22px]
  h-[22px]
  rounded-md
  corner-continuous
  bg-white/14
  active:bg-white/28
  open:bg-white/28
`;

const Picture = tiwi(Image)`
  w-4
  h-4
`;

const Dot = tiwi.view`
  absolute
  -top-px
  -end-px
  w-1.5
  h-1.5
  rounded-full
  bg-danger
`;

//
// Component.
//

export const AppStatusItem: FC<AppStatusItemProps> = props => {
  const { icon, isMenuInitiallyOpen, testID } = props;
  const { appId, name, appIcon, picture, title, wantsAttention } = icon;
  const controller = useAppStatusMenu(appId);
  const { onMenuOpenChange, open, quit, quitByForce } = controller;
  const description = !wantsAttention ? title : title ? t`${title}, wants attention` : t`Wants attention`;

  const onAction = (value: string) => {
    switch (value) {
      case "open":
        return open();
      case "quit":
        return quit();
      case "quitByForce":
        return quitByForce();
    }
  };

  return (
    <Menu
      label={name}
      entries={appStatusMenu(name, controller)}
      align="end"
      isInitiallyOpen={isMenuInitiallyOpen}
      testID={testID}
      trigger={
        <ItemBox label={name} description={description} testID={`${testID}-item`}>
          {picture ? <Picture source={{ pixels: picture }} isDecorative /> : <AppIcon icon={appIcon} size={16} />}
          {wantsAttention ? <Dot role="none" /> : undefined}
        </ItemBox>
      }
      onAction={onAction}
      onOpenChange={onMenuOpenChange}
    />
  );
};

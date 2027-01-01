// The icons of apps that ask for one in the bar, each with its app's name and icon: their controller
// (T2301; kit/docs/app-structure.md). Whose an icon is comes from the app's sandbox
// (desktop/system/README.md, `statusIcons`); its title and its picture are what the app says.
import { useMemo } from "react";
import { controller, decodedImage, type DecodedImage } from "@rouge-kit/react";
import { statusIcons, useSystemValue, type AppIconFile } from "@rouge-kit/system";
import { useInstalledNames } from "@rouge-kit/shell-app-states/names";
import { pictureOnBlack } from "./pictureOnBlack.ts";

//
// Types.
//

export interface AppStatusIcon {
  readonly id: number;
  /** Known by its sandbox, never by what it says. */
  readonly appId: string;
  /** The app's name, or its whole id where it has none. */
  readonly name: string;
  /** The app's own icon, for one that sends no picture that can be drawn. */
  readonly appIcon: AppIconFile | undefined;
  readonly picture: DecodedImage | undefined;
  /** What the app says of it, where that is more than its name. */
  readonly title: string | undefined;
  readonly wantsAttention: boolean;
}

export interface AppStatusIconsController {
  /** The newest first, without those that have nothing to show now. */
  readonly icons: readonly AppStatusIcon[];
}

//
// Controller.
//

export const useAppStatusIcons = controller(function useAppStatusIcons(): AppStatusIconsController {
  const items = useSystemValue(statusIcons.items);
  const installed = useInstalledNames();
  const shown = useMemo(() => (items.kind === "value" ? items.value.icons : []).filter((item) => item.state !== "passive").reverse(), [items]);

  // Small ones, at most ten times a second: each goes with its object.
  const pictures = useMemo(() => shown.map(({ picture }) => {
    const made = picture && decodedImage(pictureOnBlack(picture));
    return made?.kind === "decoded" ? made.image : undefined;
  }), [shown]);

  const icons = shown.map(({ id, appId, title, state }, i) => {
    const name = (installed.kind === "value" ? installed.value.names.get(appId) : undefined) ?? appId;
    return {
      id,
      appId,
      name,
      appIcon: installed.kind === "value" ? installed.value.icons.get(appId) : undefined,
      picture: pictures[i],
      title: title === name ? undefined : title,
      wantsAttention: state === "attention",
    };
  });
  return { icons };
});

// A screen of 1440 by 900 points with one app in full screen and the menu bar over it (T1639). The
// bar is the desktop's own, black, and comes down over the app, which stays where it is; the
// desktop's rounded corners come with it (fullScreenCrop.tsx).
import { useEffect, useLayoutEffect, useRef, type FC } from "react";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { STANDARD_COMMANDS, useCommandRegistry } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";
import { BarMenuContext } from "./bar-menu-context.ts";
import { DesktopBar } from "./desktop.tsx";
import { FULL_SCREEN_KEYMAP, fullScreenMenus } from "./full-screen-menus.ts";
import { FullScreenApp } from "./fullScreenApp.tsx";
import { FullScreenCrop } from "./fullScreenCrop.tsx";
import type { FullScreenApp as AppKind } from "./useFullScreenBar.ts";

//
// Props.
//

interface FullScreenScreenProps {
  readonly app: AppKind;
  readonly isFullScreen: boolean;
  readonly isBarShown: boolean;
  /** Reduce Motion: bar and corners fade in place. */
  readonly isReduced: boolean;
  /** Previews only: no scene moves. */
  readonly isStill: boolean;
  /** Previews only: this menu of the bar open. */
  readonly openMenu: string | undefined;
  /** As MenuBar's: the key asked for the first menu. */
  readonly openRequest: number;
  /** Each new number above 0 gives the app the keyboard back: a bar's menu would otherwise leave it
   *  on its title, which goes away with the bar. */
  readonly handBack: number;
  readonly onHold: (isDown: boolean) => void;
  readonly onMenu: (title: string, isOpen: boolean) => void;
  readonly onLeave: () => void;
  readonly onEnter: () => void;
}

//
// Style.
//

const Screen = tiwi.view`
  relative
  w-[1440px]
  h-[900px]
  overflow-hidden

  ${{
    wallpaper: `
      bg-linear-to-br
      from-[#3d4a5c]
      via-[#5b4a6b]
      to-[#8a6a52]
    `,
  }}
`;

// Where the keyboard goes back to after the key's menu: the app's place, with nothing to see. Apart
// from the app's own area, which hears the pointer and would be read as a button if it took focus.
const KeyboardHome = tiwi.view`
  absolute
  inset-0
`;

const AppArea = tiwi.view`
  absolute
  inset-0
  flex
  flex-col

  ${{
    windowed: `
      items-center
      justify-center
    `,
  }}
`;

//
// Component.
//

export const FullScreenScreen: FC<FullScreenScreenProps> = props => {
  const { app, isFullScreen, isBarShown, isReduced, isStill, openMenu, openRequest, handBack, onHold, onMenu, onLeave, onEnter } = props;
  const name = app === "film" ? t.string`Film` : app === "library" ? t.string`Library` : t.string`Game`;
  const commands = useCommandRegistry(FULL_SCREEN_KEYMAP, fullScreenMenus(name));
  // The menus' items are there to be seen as usable: each does nothing.
  useLayoutEffect(() => {
    const handlers = STANDARD_COMMANDS.map((c) => commands.register(commands.root, c, () => {}, { isEnabled: true }));
    return () => handlers.forEach((h) => h.remove());
  }, [commands]);
  const area = useRef<HostNode>(null);
  useEffect(() => {
    if (handBack && area.current) {
      native.focus(area.current);
    }
  }, [handBack]);
  const pressApp = () => {
    onHold(true);
    onHold(false);
  };

  return (
    <Screen role="none" testID="full-screen" $wallpaper={!isFullScreen}>
      <KeyboardHome ref={area} focusable role="group" aria-label={name} testID="full-screen-home" />
      <AppArea
        role="none"
        testID="full-screen-app"
        $windowed={!isFullScreen}
        onTrack={(e) => {
          if (e.phase !== "move") {
            onHold(e.phase === "down");
          }
        }}
      >
        <FullScreenApp key={app} app={app} name={name} isFullScreen={isFullScreen} isStill={isStill} onPress={pressApp} onZoom={onEnter} />
      </AppArea>
      <FullScreenCrop isShown={!isFullScreen || isBarShown} isReduced={isReduced}>
        <BarMenuContext.Provider value={onMenu}>
          <DesktopBar
            look="black"
            style={{ h: 28, pl: 8, pr: 8 }}
            app={{ id: app, name, commands, defaultOpen: openMenu, openRequest, hasNameMenu: true }}
            clock={undefined}
            testID="full-screen-desktop"
            onLeaveFullScreen={isFullScreen ? onLeave : undefined}
          />
        </BarMenuContext.Provider>
      </FullScreenCrop>
    </Screen>
  );
};

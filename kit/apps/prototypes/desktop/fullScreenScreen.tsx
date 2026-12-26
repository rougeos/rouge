// A screen of 1440 by 900 points with one app in full screen and the menu bar over it (T1639). The
// bar is the desktop's own, black, and slides over the app, which keeps its size.
import { useLayoutEffect, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { STANDARD_COMMANDS, useCommandRegistry } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";
import { BarMenuContext } from "./bar-menu-context.ts";
import { DesktopBar } from "./desktop.tsx";
import { FULL_SCREEN_KEYMAP, FULL_SCREEN_MENUS } from "./full-screen-menus.ts";
import { FullScreenApp } from "./fullScreenApp.tsx";
import type { FullScreenApp as AppKind } from "./useFullScreenBar.ts";

//
// Props.
//

interface FullScreenScreenProps {
  readonly app: AppKind;
  readonly isFullScreen: boolean;
  readonly isBarShown: boolean;
  readonly hasWayOut: boolean;
  /** The app's picture moves down with the bar, at its own size; otherwise the bar covers its top. */
  readonly isMovedDown: boolean;
  /** Previews only: no scene moves. */
  readonly isStill: boolean;
  /** Previews only: this menu of the bar open. */
  readonly openMenu: string | undefined;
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

// It takes the bar's own class as it moves, so that its top edge stays on the bar's lower edge.
const AppArea = tiwi.view`
  absolute
  inset-x-0
  h-[900px]
  flex
  flex-col

  ${{
    at: {
      still: "top-0",
      back: `
        top-0
        motion-move-out
      `,
      down: `
        top-7
        motion-move
      `,
    },
    windowed: `
      items-center
      justify-center
    `,
  }}
`;

// The bar's place: above the screen's top edge, or on it. It moves and does not fade; with Reduce
// Motion the renderer fades it where it lands (the standard's Move).
const BarPlace = tiwi.view`
  absolute
  inset-x-0

  ${{
    at: {
      away: `
        -top-7
        motion-move-out
      `,
      down: `
        top-0
        motion-move
      `,
    },
  }}
`;

//
// Component.
//

export const FullScreenScreen: FC<FullScreenScreenProps> = props => {
  const { app, isFullScreen, isBarShown, hasWayOut, isMovedDown, isStill, openMenu, onHold, onMenu, onLeave, onEnter } = props;
  const commands = useCommandRegistry(FULL_SCREEN_KEYMAP, FULL_SCREEN_MENUS);
  const name = app === "film" ? t.string`Film` : app === "library" ? t.string`Library` : t.string`Game`;
  // The menus' items are there to be seen as usable: each does nothing.
  useLayoutEffect(() => {
    const handlers = STANDARD_COMMANDS.map((c) => commands.register(commands.root, c, () => {}, { isEnabled: true }));
    return () => handlers.forEach((h) => h.remove());
  }, [commands]);
  const pressApp = () => {
    onHold(true);
    onHold(false);
  };

  return (
    <Screen role="none" testID="full-screen" $wallpaper={!isFullScreen}>
      <AppArea
        role="none"
        testID="full-screen-app"
        $windowed={!isFullScreen}
        $at={!isFullScreen || !isMovedDown ? "still" : isBarShown ? "down" : "back"}
        onTrack={(e) => {
          if (e.phase !== "move") {
            onHold(e.phase === "down");
          }
        }}
      >
        <FullScreenApp key={app} app={app} name={name} isFullScreen={isFullScreen} isStill={isStill} onPress={pressApp} onZoom={onEnter} />
      </AppArea>
      <BarPlace role="none" testID="full-screen-bar" $at={isFullScreen && !isBarShown ? "away" : "down"}>
        <BarMenuContext.Provider value={onMenu}>
          <DesktopBar
            look="black"
            style={{ h: 28, pl: 8, pr: 8 }}
            app={{ id: app, name, commands, defaultOpen: openMenu }}
            clock={undefined}
            testID="full-screen-desktop"
            onLeaveFullScreen={isFullScreen && hasWayOut ? onLeave : undefined}
          />
        </BarMenuContext.Provider>
      </BarPlace>
    </Screen>
  );
};

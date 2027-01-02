import { controller } from "@rouge-kit/react";
import {
  current, useSystemValue, useSystemWrite, type appearance, type AppearanceSettings, type SystemRefusal,
  type SystemValue, type wallpaper,
} from "@rouge-kit/system";
import { DEFAULT_ACCENT } from "./accents.ts";

//
// Types.
//

export interface AppearanceChanges {
  /** Undefined is automatic. */
  readonly onScheme: (scheme: AppearanceSettings["colorScheme"]) => void;
  readonly onAccent: (color: string) => void;
  readonly onFollow: (isFollowing: boolean) => void;
}

export interface AppearanceController {
  readonly value: SystemValue<AppearanceSettings>;
  /** What is behind everything: its picture, or none for the gradient. Undefined: not known. */
  readonly desktop: { readonly picture: string | undefined } | undefined;
  /** The last write's; what is shown is always what was read back. */
  readonly refusal: SystemRefusal | undefined;
  /** None while there is no reading to change. */
  readonly changes: AppearanceChanges | undefined;
}

//
// Controller.
//

export const useAppearance = controller(function useAppearance(
  appearanceSource: typeof appearance.settings, wallpaperSource: typeof wallpaper.settings,
): AppearanceController {
  const value = useSystemValue(appearanceSource);
  const behind = useSystemValue(wallpaperSource);
  const { set, refusal } = useSystemWrite(appearanceSource);
  // A press from a page drawn before the reading went says nothing about what is there now.
  const now = () => {
    const read = current(appearanceSource);
    return read.kind === "value" ? read.value : undefined;
  };
  const isKnown = behind.kind === "value" && (behind.value.picture !== undefined || behind.value.choice !== "picture");

  return {
    value,
    desktop: isKnown ? { picture: behind.value.picture } : undefined,
    refusal,
    changes: value.kind !== "value" ? undefined : {
      onScheme: colorScheme => {
        const settings = now();
        if (settings && settings.colorScheme !== colorScheme) {
          set({ colorScheme });
        }
      },
      // Also the color there is, while it follows the wallpaper: a color picked stays.
      onAccent: accentColor => {
        const settings = now();
        if (settings && (settings.accentFollowsWallpaper === true || (settings.accentColor ?? DEFAULT_ACCENT) !== accentColor)) {
          set({ accentColor });
        }
      },
      onFollow: accentFollowsWallpaper => {
        if (now()) {
          set({ accentFollowsWallpaper });
        }
      },
    },
  };
});

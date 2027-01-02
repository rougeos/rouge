// Appearance's two tabs as the window's page draws them (T3219), over made-up readings: nothing here
// reads or changes this computer's look. The window's frame is not drawn: its sizes here are the
// content column's, in the window as it opens and at its smallest.
import { join } from "node:path";
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { SegmentedControl } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { fake, Fakes } from "@rouge-kit/react";
import { AppearancePage } from "./appearancePage.tsx";
import { SettingsPage } from "./settingsPage.tsx";
import { useAppearance } from "./useAppearance.ts";
import { SHIPPED, useWallpaper } from "./useWallpaper.ts";
import { WallpaperPage } from "./wallpaperPage.tsx";

//
// Constants.
//

// The canvas is run from kit/, where its bundle does not say where this file was.
const FOLDER = join(process.cwd(), "../apps/onboarding/wallpapers");
const OFFERED = SHIPPED.map(name => ({ name, path: join(FOLDER, `${name}.webp`) }));
const SUNSET = OFFERED[0]!.path;
// The two pages' controllers are faked: no service is given to them.
const NONE = undefined as never;

const nothing = () => {};
const readings = (isKnown: boolean) => [
  fake(useAppearance, () => ({
    value: isKnown
      ? { kind: "value", value: {
        colorScheme: undefined, accentColor: "#f0b100", accentFollowsWallpaper: false, contrast: undefined,
        isMotionReduced: undefined, isColoringOtherApps: undefined,
      } }
      : { kind: "noService" },
    desktop: { picture: SUNSET },
    refusal: undefined,
    changes: isKnown ? { onScheme: nothing, onAccent: nothing, onFollow: nothing } : undefined,
  })),
  fake(useWallpaper, () => ({
    value: isKnown ? { kind: "value", value: { picture: SUNSET, choice: "picture" } } : { kind: "noService" },
    offered: OFFERED,
    chosen: isKnown ? "Sunset" : undefined,
    refusal: undefined,
    onChoose: isKnown ? nothing : undefined,
  })),
];

const STAGE = { group: "Apps/Settings", padding: 0 } as const;
const WIDE = [780, 628] as const;
const NARROW = [520, 428] as const;

//
// Props.
//

interface ExampleProps {
  readonly tab: "theme" | "wallpaper";
  readonly isKnown?: boolean;
}

//
// Component.
//

const Example: FC<ExampleProps> = props => {
  const { tab, isKnown = true } = props;

  return (
    <Fakes fakes={readings(isKnown)}>
      <SettingsPage pageKey={tab} topKey={undefined} label={t`Appearance`} tabs={(
        <SegmentedControl label={t`Parts of Appearance`} value={tab}
          options={[{ value: "theme", label: t`Theme` }, { value: "wallpaper", label: t`Wallpaper` }]} />
      )}>
        {tab === "theme"
          ? <AppearancePage appearanceSettings={NONE} wallpaperSettings={NONE} />
          : <WallpaperPage wallpaperSettings={NONE} folder={FOLDER} />}
      </SettingsPage>
    </Fakes>
  );
};

export const Theme = entry("Appearance: theme", () => <Example tab="theme" />, { ...STAGE, size: [...WIDE] });
export const ThemeNarrow = entry("Appearance: theme, smallest", () => <Example tab="theme" />, { ...STAGE, size: [...NARROW] });
export const Wallpaper = entry("Appearance: wallpaper", () => <Example tab="wallpaper" />, { ...STAGE, size: [...WIDE] });
export const WallpaperNarrow = entry("Appearance: wallpaper, smallest", () => <Example tab="wallpaper" />, { ...STAGE, size: [...NARROW] });
export const Away = entry("Appearance: no service", () => <Example tab="theme" isKnown={false} />, { ...STAGE, size: [...NARROW] });

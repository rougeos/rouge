import type { FC } from "react";
import { Column, contrast, Icon, Pressable, Row, Switch } from "@rouge-kit/components";
import { check } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { useAccent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { SetupWallpaper } from "./setupWallpaper.tsx";
import type { SetupTheme, SetupWallpaper as PictureName } from "./useSetupAppearance.ts";
import { ThemePreview } from "./themePreview.tsx";

//
// Constants.
//

const WALLPAPER_ACCENTS: Record<PictureName, string> = {
  Sunset: "#db6639",
  Glacier: "#368ad8",
  Spectrum: "#9565db",
  Fog: "#747981",
  Night: "#5263a5",
};

//
// Props.
//

interface SetupAppearanceProps {
  readonly directory: string;
  readonly theme: SetupTheme;
  readonly wallpaper: PictureName | "gradient" | "current" | undefined;
  readonly picture: string | undefined;
  readonly isMatching: boolean;
  readonly isDisabled: boolean;
  readonly accent: string | undefined;
  readonly onTheme: (theme: SetupTheme) => void;
  readonly onWallpaper: (id: PictureName) => void;
  readonly onAccent: (color: string | undefined) => void;
}

//
// Style.
//

const Choices = tiwi(Column)`
  gap-section
`;

const Field = tiwi(Column)`
  gap-controls
`;

const Caption = tiwi(Row)`
  items-center
  justify-between
`;

const Label = tiwi.text`
  text-sm
  text-primary
  font-medium
`;

const Current = tiwi.text`
  text-sm
  text-secondary-solid
`;

const Palette = tiwi(Row)`
  justify-between
`;

const Theme = tiwi(Pressable)`
  flex
  flex-col
  w-[120px]
  gap-related
  rounded-xl
  corner-continuous
  focus-visible:ring-2
  ring-focus-ring
`;

const Name = tiwi.text`
  text-sm
  text-center
  text-secondary-solid

  ${{
    selected: `
      text-primary
      font-semibold
    `,
  }}
`;

const Tile = tiwi(Pressable)`
  relative
  flex
  flex-col
  w-[72px]
  h-11
  items-center
  justify-center
  overflow-hidden
  rounded-xl
  corner-continuous
  focus-visible:ring-2
  ring-focus-ring
`;

const Mark = tiwi(Column)`
  size-6
  rounded-full
  items-center
  justify-center
  bg-black/60
  text-white
`;

const Swatch = tiwi(Pressable)`
  flex
  flex-col
  size-7
  rounded-full
  items-center
  justify-center
  disabled:opacity-disabled
  focus-visible:ring-2
  ring-focus-ring
`;

//
// Component.
//

export const SetupAppearance: FC<SetupAppearanceProps> = props => {
  const { directory, theme, wallpaper, picture, isMatching, isDisabled, accent, onTheme, onWallpaper, onAccent } = props;
  const themes = [
    { id: "automatic", label: t`Auto` },
    { id: "light", label: t`Light` },
    { id: "dark", label: t`Dark` },
  ] as const;
  const wallpapers = [
    { id: "Sunset", label: t`Sunset` },
    { id: "Glacier", label: t`Glacier` },
    { id: "Spectrum", label: t`Spectrum` },
    { id: "Fog", label: t`Fog` },
    { id: "Night", label: t`Night` },
  ] as const;
  const colors = [
    { id: "rose", value: "#df5477", label: t`Rose` },
    { id: "orange", value: WALLPAPER_ACCENTS.Sunset, label: t`Orange` },
    { id: "gold", value: "#f0b100", label: t`Gold` },
    { id: "jade", value: "#1caa87", label: t`Jade` },
    { id: "teal", value: "#53a3b3", label: t`Teal` },
    { id: "blue", value: WALLPAPER_ACCENTS.Glacier, label: t`Blue` },
    { id: "indigo", value: WALLPAPER_ACCENTS.Night, label: t`Indigo` },
    { id: "violet", value: WALLPAPER_ACCENTS.Spectrum, label: t`Violet` },
    { id: "gray", value: WALLPAPER_ACCENTS.Fog, label: t`Gray` },
  ];
  const systemAccent = useAccent();
  // Before Finish the default picture and its matched accent may both be unsaved.
  const active = isMatching && wallpaper && wallpaper !== "gradient" && wallpaper !== "current"
    ? WALLPAPER_ACCENTS[wallpaper] : accent ?? systemAccent;

  return (
    <Choices>
      <Palette role="group" aria-label={t`Theme`} focusGroup focusFollows testID="setup-appearance">
        {themes.map(({ id, label }) => {
          const isSelected = theme === id;
          const choose = isDisabled ? undefined : () => onTheme(id);
          return (
            <Theme key={id} label={label} isPressed={isSelected} isSelected={isSelected} isDisabled={isDisabled} keys={["Enter"]}
              testID={`setup-theme-${id}`} onPress={choose} onKeyDown={choose}>
              <ThemePreview theme={id} picture={picture} accent={active} isSelected={isSelected} />
              <Name $selected={isSelected}>{label}</Name>
            </Theme>
          );
        })}
      </Palette>
      <Field>
        <Caption>
          <Label><Tr>Wallpaper</Tr></Label>
          <Current>{wallpapers.find(item => item.id === wallpaper)?.label}</Current>
        </Caption>
        <Palette role="group" aria-label={t`Wallpaper`} focusGroup focusFollows>
          {wallpapers.map(({ id, label }) => {
            const isSelected = wallpaper === id;
            const choose = isDisabled ? undefined : () => onWallpaper(id);
            return (
              <Tile key={id} label={label} isPressed={isSelected} isSelected={isSelected} isDisabled={isDisabled} keys={["Enter"]}
                testID={`setup-wallpaper-${id}`} onPress={choose} onKeyDown={choose}>
                <SetupWallpaper picture={directory + "/" + id + ".webp"} />
                {isSelected ? <Mark role="none"><Icon icon={check} size={16} stroke={2.5} /></Mark> : undefined}
              </Tile>
            );
          })}
        </Palette>
      </Field>
      <Field>
        <Caption>
          <Label><Tr>Accent Color</Tr></Label>
          <Switch isChecked={isMatching} isDisabled={isDisabled} testID="setup-accent-match"
            onChange={match => onAccent(match ? undefined : active)}>{t`Match Wallpaper`}</Switch>
        </Caption>
        <Palette role="group" aria-label={t`Accent Color`} focusGroup focusFollows testID="setup-accent">
          {colors.map(({ id, value, label }) => {
            const isSelected = active === value;
            const ink = contrast(value, "#ffffff") > contrast(value, "#000000") ? "#ffffff" : "#000000";
            const choose = isMatching || isDisabled ? undefined : () => onAccent(value);
            return (
              <Swatch key={id} label={label} isPressed={isSelected} isSelected={isSelected} isDisabled={isMatching || isDisabled}
                style={{ fill: value, color: ink }} testID={`setup-accent-${id}`}
                keys={["Enter"]} onPress={choose} onKeyDown={choose}>
                {isSelected ? <Icon icon={check} size={16} stroke={2.5} /> : undefined}
              </Swatch>
            );
          })}
        </Palette>
      </Field>
    </Choices>
  );
};

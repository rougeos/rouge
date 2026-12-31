import type { FC } from "react";
import { Column, Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { SetupWallpaper } from "./setupWallpaper.tsx";
import type { SetupTheme } from "./useSetupAppearance.ts";

//
// Props.
//

interface ThemePreviewProps {
  readonly theme: SetupTheme;
  readonly picture: string | undefined;
  readonly accent: string;
  readonly isSelected: boolean;
}

//
// Style.
//

const Desktop = tiwi(Row)`
  relative
  h-[76px]
  overflow-hidden
  items-center
  justify-center
  rounded-xl
  corner-continuous

  ${{
    selected: `
      ring-2
      ring-accent
    `,
  }}
`;

const Window = tiwi(Row)`
  w-20
  h-12
  overflow-hidden
  rounded-md
  corner-continuous
  shadow-sm
`;

const Half = tiwi(Column)`
  w-10
  overflow-hidden

  ${{
    end: "items-end",
  }}
`;

const Frame = tiwi(Row)`
  w-20
  h-12
  p-0.5
  bg-[#e1e4ea]

  ${{
    dark: "bg-[#31343c]",
  }}
`;

const Sidebar = tiwi(Column)`
  w-6
  px-0.5
  justify-center
  gap-1
`;

const Controls = tiwi(Row)`
  gap-0.5
`;

const Dot = tiwi.view`
  size-1
  rounded-full
`;

const Selection = tiwi.view`
  h-1.5
  rounded-sm
`;

const Page = tiwi(Column)`
  grow
  gap-1
  justify-center
  px-1.5
  rounded-[4px]
  bg-white

  ${{
    dark: "bg-[#15171c]",
  }}
`;

const Line = tiwi.view`
  h-[3px]
  rounded-full
  bg-black/20

  ${{
    dark: "bg-white/30",
    short: "w-4",
    medium: "w-8",
  }}
`;

//
// Component.
//

export const ThemePreview: FC<ThemePreviewProps> = props => {
  const { theme, picture, accent, isSelected } = props;
  // The two halves of the same window show both appearances together in Auto.
  const halves = [theme === "dark", theme !== "light"];
  return (
    <Desktop role="none" $selected={isSelected}>
      <SetupWallpaper picture={picture} />
      <Window role="none">
        {halves.map((isDark, index) => (
          <Half key={index} role="none" $end={index === 1}>
            <Frame role="none" $dark={isDark}>
              <Sidebar role="none">
                <Controls role="none">
                  {["#ed6259", "#edb448", "#44bb61"].map(color => (
                    <Dot role="none" key={color} style={{ fill: color }} />
                  ))}
                </Controls>
                <Selection role="none" style={{ fill: accent }} />
                <Line role="none" $dark={isDark} $short />
              </Sidebar>
              <Page role="none" $dark={isDark}>
                <Line role="none" $dark={isDark} $medium />
                <Line role="none" $dark={isDark} />
                <Line role="none" $dark={isDark} $medium />
              </Page>
            </Frame>
          </Half>
        ))}
      </Window>
    </Desktop>
  );
};

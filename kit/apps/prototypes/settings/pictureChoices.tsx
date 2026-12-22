// A choice among pictures (LOCAL, for T279: a "picture picker"; light or dark, the wallpaper):
// each choice a small picture with its name under it, the chosen one framed in the accent. The
// pictures are drawn here from their kind: a window in light, in dark, or half and half; a
// wallpaper's colors. Nothing changes under the pointer.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Pressable, Row } from "@rouge-kit/components";

//
// Types.
//

export type PictureKind = "light" | "dark" | "auto" | "dunes" | "gold" | "dust" | "bands" | "night";

export interface PictureChoice {
  readonly value: string;
  readonly label: string;
  readonly picture: PictureKind;
}

//
// Props.
//

interface PictureChoicesProps {
  readonly label: string;
  readonly choices: readonly PictureChoice[];
  readonly value: string;
  readonly testID: string;
  readonly onChange: (value: string) => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  gap-3
  w-full
  flex-wrap
`;

const Choice = tiwi(Pressable)`
  flex
  flex-col
  min-w-0
  items-center
  gap-1.5
`;

const Frame = tiwi.view`
  p-0.5
  rounded-[9px]
  corner-continuous
  border-2
  border-transparent

  ${{
    chosen: "border-accent",
  }}
`;

const Picture = tiwi(Column)`
  w-[84px]
  h-[54px]
  rounded-[6px]
  corner-continuous
  overflow-hidden
  border
  border-line-1

  ${{
    kind: {
      light: "bg-[#ececec]",
      dark: "bg-[#262626]",
      auto: `
        bg-linear-to-r
        from-[#ececec]
        from-50%
        to-[#262626]
        to-50%
      `,
      dunes: `
        bg-linear-to-b
        from-[#f4c58a]
        to-[#b4643a]
      `,
      gold: `
        bg-linear-to-br
        from-[#3a2a12]
        to-[#c99a3b]
      `,
      dust: `
        bg-linear-to-b
        from-[#c9c2d6]
        to-[#6f6884]
      `,
      bands: `
        bg-linear-to-r
        from-[#2e5e8c]
        to-[#8fc1b5]
      `,
      night: `
        bg-linear-to-b
        from-[#0d1b2a]
        to-[#3d4a5c]
      `,
    },
  }}
`;

// A window in the picture, for light, dark and automatic.
const Window = tiwi.view`
  ms-3
  mt-3
  w-[60px]
  h-[34px]
  rounded-[4px]

  ${{
    kind: {
      light: "bg-white",
      dark: "bg-[#121212]",
      auto: `
        bg-linear-to-r
        from-white
        from-50%
        to-[#121212]
        to-50%
      `,
    },
  }}
`;

const Name = tiwi.text`
  text-[12px]
  text-primary
`;

//
// Component.
//

const WINDOWED = new Set<PictureKind>(["light", "dark", "auto"]);

export const PictureChoices: FC<PictureChoicesProps> = props => {
  const { label, choices, value, testID, onChange } = props;

  return (
    <Layout role="radiogroup" aria-label={label} testID={testID}>
      {choices.map((c) => (
        <Choice key={c.value} label={c.label} testID={`${testID}-${c.value}`} onPress={() => onChange(c.value)}>
          <Frame role="none" $chosen={c.value === value}>
            <Picture role="none" $kind={c.picture}>
              {WINDOWED.has(c.picture) ? <Window role="none" $kind={c.picture as "light" | "dark" | "auto"} /> : null}
            </Picture>
          </Frame>
          <Name>{c.label}</Name>
        </Choice>
      ))}
    </Layout>
  );
};

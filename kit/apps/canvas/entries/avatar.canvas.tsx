// The avatar (T2594): the person's picture of the lock screen, sign-in and setup, at the sizes where
// its line changes width, on a screen of the app (light or dark) and on a wallpaper. A picture that
// cannot be drawn leaves the initials. The picture is one of the test pictures of ours
// (tests/data/pictures), found from the folder the canvas runs in: no photo of a person is kept here.
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Row } from "@rouge-kit/components";
import { Avatar, GoldBackground, type AvatarMeasure } from "@rouge-kit/lock-look";
import type { ImageSource } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const NAME = "Jamie Park";
const COLOR = "#40789b";

const SIZES: readonly AvatarMeasure[] = [
  { d: 24, text: 10, line: 12 }, { d: 32, text: 13, line: 16 }, { d: 56, text: 21, line: 25 },
  { d: 96, text: 36, line: 44 }, { d: 128, text: 48, line: 59 },
];

const PICTURES = (() => {
  for (let d = process.cwd(); ; d = dirname(d)) {
    if (existsSync(join(d, "tests/data/pictures"))) return join(d, "tests/data/pictures");
    if (dirname(d) === d) return join(process.cwd(), "tests/data/pictures");
  }
})();

const KINDS: readonly { readonly title: string; readonly name: string; readonly picture?: ImageSource }[] = [
  { title: "Initials", name: NAME },
  { title: "A picture", name: NAME, picture: { path: join(PICTURES, "card.jpg") } },
  { title: "A picture that cannot be drawn", name: NAME, picture: { path: join(PICTURES, "corrupt.png") } },
  { title: "A name with no letter", name: "" },
];

//
// Props.
//

interface KindsProps {
  readonly isOnWallpaper: boolean;
}

//
// Style.
//

const Page = tiwi(Column)`
  p-4
  gap-4
`;

const Screen = tiwi(Column)`
  w-[560px]
  p-4
  gap-3
  rounded-xl
  bg-surface-1
`;

const Wallpaper = tiwi.view`
  w-[560px]
  h-[640px]
  overflow-hidden
  rounded-xl
`;

const Over = tiwi(Column)`
  p-4
  gap-3
`;

const Line = tiwi(Row)`
  h-[128px]
  items-center
  gap-4
`;

const Title = tiwi.text`
  w-[120px]
  shrink-0
  text-xs
  text-secondary
  whitespace-normal

  ${{
    onWallpaper: `text-white`,
  }}
`;

//
// Component.
//

const Kinds: FC<KindsProps> = props => {
  const { isOnWallpaper } = props;

  return (
    <>
      {KINDS.map(({ title, name, picture }) => (
        <Line key={title}>
          <Title $onWallpaper={isOnWallpaper}>{title}</Title>
          {SIZES.map(size => (
            <Avatar key={size.d} name={name} color={COLOR} size={size} picture={picture} isOnWallpaper={isOnWallpaper} />
          ))}
        </Line>
      ))}
    </>
  );
};

//
// Entries.
//

export const OnScreen = entry("Sizes, on a screen", () => (
  <Page>
    <Screen>
      <Kinds isOnWallpaper={false} />
    </Screen>
  </Page>
), { group: "Components/Avatar", size: [592, 640], padding: 0 });

export const OnWallpaper = entry("Sizes, on a wallpaper", () => (
  <Page>
    <Wallpaper>
      <GoldBackground w={560} h={640} color={COLOR} speed={1} density="medium" isFrozen />
      <Over role="none" style={{ abs: [0, 0, 0, 0] }}>
        <Kinds isOnWallpaper />
      </Over>
    </Wallpaper>
  </Page>
), { group: "Components/Avatar", size: [592, 672], padding: 0 });

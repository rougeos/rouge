// The avatar's border (T2594), for the owner to choose: today's `Avatar` beside three other borders, at
// the sizes it is drawn in and in a piece of setup and of the sign-in screen. The three are drawn by a copy
// here; the shipped control is unchanged until one is chosen. No control draws a photo yet: a photo is
// drawn here in the same circle and border. The portraits are not in the repository; dev/avatar-photos
// fetches them (and names their source and license).
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, initialsOf, Row, SegmentedControl } from "@rouge-kit/components";
import { Avatar, GoldBackground, type AvatarMeasure } from "@rouge-kit/lock-look";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

type Way = "today" | "grows" | "brighter" | "both" | "line";

type Portrait = "pale-background" | "light-gray" | "dark" | "charcoal" | "busy" | "colorful";

//
// Constants.
//

const NAME = "Jamie Park";
const COLOR = "#40789b";
const FOOT = "#2d546d";

/** 24: the sign-in screen's row of people. 56: setup. 96: lock and sign-in. The rest: the lock prototype. */
const SIZES: readonly AvatarMeasure[] = [
  { d: 24, text: 10, line: 12 }, { d: 32, text: 13, line: 16 }, { d: 56, text: 21, line: 25 },
  { d: 72, text: 27, line: 33 }, { d: 96, text: 36, line: 44 }, { d: 128, text: 48, line: 59 },
];
const SETUP = SIZES[2]!;
const SIGN_IN = SIZES[4]!;

const WAYS: readonly { readonly way: Way; readonly title: string; readonly detail: string }[] = [
  { way: "today", title: "Today", detail: "Half a point of white at every size" },
  { way: "grows", title: "A: grows with the picture", detail: "Half a point to 32, 1 at 56 and 72, 1.5 at 96, 2 at 128" },
  { way: "brighter", title: "B: brighter, not wider", detail: "Half a point; from 56 up twice as white" },
  { way: "both", title: "C: wider and a little brighter", detail: "A's widths; from 56 up half as white again" },
  { way: "line", title: "D: dark line in light", detail: "C in dark; in light, C's widths in a faint black (on sign-in, C)" },
];

const PORTRAITS: readonly { readonly value: Portrait; readonly label: string }[] = [
  { value: "pale-background", label: "Near white" },
  { value: "light-gray", label: "Light gray" },
  { value: "dark", label: "Black" },
  { value: "charcoal", label: "Dark" },
  { value: "busy", label: "Busy" },
  { value: "colorful", label: "Colorful" },
];

/** build/avatar-photos of the checkout, found from the folder the canvas runs in. */
const PHOTOS = (() => {
  for (let d = process.cwd(); ; d = dirname(d)) {
    if (existsSync(join(d, "build/avatar-photos"))) return join(d, "build/avatar-photos");
    if (dirname(d) === d) return "";
  }
})();

const pathOf = (portrait: Portrait) => join(PHOTOS, `${portrait}.jpg`);

const MISSING = "The photos are missing: run kit/apps/canvas/dev/avatar-photos, then open this again.";

/** The sizes a photo is compared at, largest first. */
const PHOTO_SIZES = [SIZES[4]!, SIZES[2]!, SIZES[1]!, SIZES[0]!];

/** The border of a way at a diameter: its width and its color. `line` is C with a faint black line in
 *  place of the white one in light. */
const borderOf = (way: Way, d: number) => {
  const isWide = way === "grows" || way === "both" || way === "line";
  const isLarge = d >= 56;
  return {
    width: isWide ? (d >= 128 ? "two" : d >= 96 ? "oneHalf" : isLarge ? "one" : "hair") : "hair",
    white: way === "line" ? (isLarge ? "lineMedium" : "lineSoft")
      : !isLarge || way === "today" || way === "grows" ? "soft" : way === "both" ? "medium" : "strong",
  } as const;
};

/** Sign-in always lies on a wallpaper, where D is as C. */
const onWallpaper = (way: Way): Way => (way === "line" ? "both" : way);

//
// Props.
//

interface DiscProps {
  readonly way: Way;
  readonly size: AvatarMeasure;
}

interface PictureProps extends DiscProps {
  /** A photo in place of the initials. */
  readonly portrait?: Portrait;
}

interface ScenesProps {
  readonly way: Way;
  readonly portrait: Portrait;
}

//
// Style.
//

const Disc = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  rounded-full

  ${{
    width: {
      hair: `border-hairline`,
      one: `border`,
      oneHalf: `border-[1.5px]`,
      two: `border-2`,
    },
    white: {
      soft: `border-white/30`,
      medium: `border-white/45`,
      strong: `border-white/60`,
      lineSoft: `
        border-black/10
        dark:border-white/30
      `,
      lineMedium: `
        border-black/10
        dark:border-white/45
      `,
    },
  }}
`;

const Initials = tiwi.text`
  text-white
  font-semibold
`;

// A picture's border is drawn over it, along its inside edge, as the disc's is.
const Photo = tiwi(Image)`
  shrink-0
  rounded-full

  ${{
    width: {
      hair: `border-hairline`,
      one: `border`,
      oneHalf: `border-[1.5px]`,
      two: `border-2`,
    },
    white: {
      soft: `border-white/30`,
      medium: `border-white/45`,
      strong: `border-white/60`,
      lineSoft: `
        border-black/10
        dark:border-white/30
      `,
      lineMedium: `
        border-black/10
        dark:border-white/45
      `,
    },
  }}
`;

const Page = tiwi(Column)`
  p-4
  gap-3
`;

const Line = tiwi(Row)`
  items-center
  gap-6
`;

const Label = tiwi(Column)`
  w-[170px]
  shrink-0
  gap-1
`;

const Title = tiwi.text`
  text-sm
  font-semibold
  text-primary
  whitespace-normal
`;

const Detail = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

// The surface setup's panel is drawn on, on its black screen.
const Sheet = tiwi(Row)`
  h-[176px]
  px-4
  gap-4
  items-center
  rounded-xl
  bg-surface-1
`;

const Screen = tiwi(Column)`
  h-[176px]
  px-3
  pt-3
  shrink-0
  bg-black
  rounded-xl
  overflow-hidden
`;

const Panel = tiwi(Column)`
  w-[276px]
  flex-1
  items-center
  justify-center
  gap-2
  rounded-t-3xl
  bg-surface-1
`;

const Heading = tiwi.text`
  text-[28px]
  leading-[34px]
  font-semibold
  text-primary
`;

const Signed = tiwi.text`
  text-base
  text-secondary-solid
`;

const Scene = tiwi.view`
  w-[220px]
  h-[176px]
  shrink-0
  overflow-hidden
`;

const Over = tiwi(Column)`
  items-center
  justify-center
  gap-3
`;

const Name = tiwi.text`
  text-[22px]
  leading-[26px]
  font-semibold
  text-white
`;

const Compared = tiwi(Column)`
  px-2
  py-4
  gap-2
`;

const Table = tiwi(Row)`
  gap-2
`;

const Ground = tiwi(Column)`
  items-center
  gap-4
  py-3
  rounded-xl
  bg-surface-1
`;

const Sizes = tiwi(Row)`
  h-[96px]
  items-center
  gap-[6px]
`;

const Smallest = tiwi(Column)`
  items-center
  gap-[6px]
`;

const Caption = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Note = tiwi.text`
  text-xs
  text-secondary
`;

const Columns = tiwi(Row)`
  flex-wrap
  gap-3
`;

const Choice = tiwi(Column)`
  w-[300px]
  gap-2
`;

const Wide = tiwi.view`
  w-[300px]
  h-[200px]
  shrink-0
  overflow-hidden
  rounded-xl
`;

//
// Component.
//

const Picture: FC<PictureProps> = props => {
  const { way, size, portrait } = props;
  const border = borderOf(way, size.d);

  if (portrait) {
    return (
      <Photo isDecorative source={{ path: pathOf(portrait) }} fit="cover" $width={border.width} $white={border.white}
        style={{ w: size.d, h: size.d }} />
    );
  }
  if (way === "today") {
    return <Avatar name={NAME} color={COLOR} size={size} />;
  }
  return (
    <Disc role="none" $width={border.width} $white={border.white}
      style={{ w: size.d, h: size.d, grad: { a: 180, s: [[0, COLOR], [1, FOOT]] } }}>
      <Initials role="none" style={{ size: size.text, lh: size.line }}>{initialsOf(NAME)}</Initials>
    </Disc>
  );
};

const Ways: FC = () => (
  <Page>
    {WAYS.map(({ way, title, detail }) => (
      <Line key={way} testID={`way-${way}`}>
        <Label>
          <Title>{title}</Title>
          <Detail>{detail}</Detail>
        </Label>
        <Sheet>
          {SIZES.map(size => <Picture key={size.d} way={way} size={size} />)}
        </Sheet>
        <Screen>
          <Panel>
            <Picture way={way} size={SETUP} />
            <Heading>Make Rouge yours</Heading>
            <Signed>Signed in as {NAME}</Signed>
          </Panel>
        </Screen>
        <Scene>
          <GoldBackground w={220} h={176} color={COLOR} speed={1} density="medium" isFrozen />
          <Over role="none" style={{ abs: [0, 0, 0, 0] }}>
            <Picture way={onWallpaper(way)} size={SIGN_IN} />
            <Name>{NAME}</Name>
          </Over>
        </Scene>
      </Line>
    ))}
  </Page>
);

const OnPhotos: FC = () => (
  <Compared>
    {PHOTOS === "" ? <Caption testID="photos-missing">{MISSING}</Caption> : null}
    <Note>Each circle at 96, 56, 32 and 24. Below 56, today to C are the same. Top row: initials.</Note>
    <Table>
      {WAYS.map(({ way, title }) => (
        <Ground key={way} testID={`photos-${way}`}>
          <Caption>{title}</Caption>
          <Sizes>
            {PHOTO_SIZES.slice(0, 2).map(size => <Picture key={size.d} way={way} size={size} />)}
            <Smallest>
              {PHOTO_SIZES.slice(2).map(size => <Picture key={size.d} way={way} size={size} />)}
            </Smallest>
          </Sizes>
          {PHOTOS === "" ? null : PORTRAITS.map(({ value }) => (
            <Sizes key={value}>
              {PHOTO_SIZES.slice(0, 2).map(size => <Picture key={size.d} way={way} size={size} portrait={value} />)}
              <Smallest>
                {PHOTO_SIZES.slice(2).map(size => <Picture key={size.d} way={way} size={size} portrait={value} />)}
              </Smallest>
            </Sizes>
          ))}
        </Ground>
      ))}
    </Table>
  </Compared>
);

const Scenes: FC<ScenesProps> = props => {
  const { way, portrait } = props;
  const shown = PHOTOS === "" ? undefined : portrait;

  return (
    <>
      <Screen>
        <Panel>
          <Picture way={way} size={SETUP} portrait={shown} />
          <Heading>Make Rouge yours</Heading>
          <Signed>Signed in as {NAME}</Signed>
        </Panel>
      </Screen>
      <Wide>
        <GoldBackground w={300} h={200} color={COLOR} speed={1} density="medium" isFrozen />
        <Over role="none" style={{ abs: [0, 0, 0, 0] }}>
          <Picture way={onWallpaper(way)} size={SIGN_IN} portrait={shown} />
          <Name>{NAME}</Name>
        </Over>
      </Wide>
    </>
  );
};

const InPlace: FC = () => {
  const [portrait, setPortrait] = useState<Portrait>("pale-background");

  return (
    <Compared>
      {PHOTOS === "" ? <Caption testID="photos-missing">{MISSING}</Caption> : null}
      <SegmentedControl label="Photo" options={[...PORTRAITS]} value={portrait} onChange={setPortrait} testID="portrait" />
      <Columns>
        {WAYS.map(({ way, title }) => (
          <Choice key={way}>
            <Caption>{title}</Caption>
            <Scenes way={way} portrait={portrait} />
          </Choice>
        ))}
      </Columns>
    </Compared>
  );
};

//
// Entries.
//

export const Photos = entry("The border on photos", () => <OnPhotos />, { group: "Components/Avatar", size: [1032, 900], padding: 0 });

export const Screens = entry("Photos in setup and on sign-in", () => <InPlace />, { group: "Components/Avatar", size: [964, 920], padding: 0 });

export const Border = entry("The border, today and three ways", () => <Ways />, { group: "Components/Avatar", size: [1320, 970], padding: 0 });

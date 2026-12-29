// The avatar's border (T2594), for the owner to choose: today's `Avatar` beside three other borders, at
// the sizes it is drawn in and in a piece of setup and of the sign-in screen. The three are drawn by a copy
// here; the shipped control is unchanged until one is chosen. The photo is made up (no control draws one yet).
import { crc32, deflateSync } from "node:zlib";
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, initialsOf, Row } from "@rouge-kit/components";
import { Avatar, GoldBackground, type AvatarMeasure } from "@rouge-kit/lock-look";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

type Way = "today" | "grows" | "brighter" | "both";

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
];

/** A made-up photograph, pale at the top, the hardest case for a white rim: a head and shoulders. */
const PHOTO = (() => {
  const n = 256;
  const rows = Buffer.alloc(n * (1 + 3 * n));
  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n; x++) {
      const isHead = (x - 128) ** 2 + (y - 108) ** 2 < 48 ** 2;
      const isBody = ((x - 128) / 100) ** 2 + ((y - 270) / 100) ** 2 < 1;
      const sky = [236 - y / 5, 238 - y / 8, 242 - y / 16];
      rows.set(isHead ? [186, 132, 104] : isBody ? [58, 72, 96] : sky, y * (1 + 3 * n) + 1 + 3 * x);
    }
  }
  const chunk = (type: string, data: Buffer) => {
    const out = Buffer.alloc(12 + data.length);
    out.writeUInt32BE(data.length, 0);
    out.write(type, 4, "latin1");
    data.copy(out, 8);
    out.writeUInt32BE(crc32(out.subarray(4, 8 + data.length)), 8 + data.length);
    return out;
  };
  const head = Buffer.from([0, 0, 1, 0, 0, 0, 1, 0, 8, 2, 0, 0, 0]);
  return { bytes: new Uint8Array(Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", head), chunk("IDAT", deflateSync(rows)), chunk("IEND", Buffer.alloc(0))])) };
})();

/** The border of a way at a diameter: its width and how white it is. */
const borderOf = (way: Way, d: number) => ({
  width: way === "grows" || way === "both" ? (d >= 128 ? "two" : d >= 96 ? "oneHalf" : d >= 56 ? "one" : "hair") : "hair",
  white: d < 56 || way === "today" || way === "grows" ? "soft" : way === "both" ? "medium" : "strong",
} as const);

//
// Props.
//

interface DiscProps {
  readonly way: Way;
  readonly size: AvatarMeasure;
}

interface PictureProps extends DiscProps {
  readonly isPhoto?: boolean;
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
    },
  }}
`;

const Initials = tiwi.text`
  text-white
  font-semibold
`;

const Photo = tiwi(Image)`
  rounded-full
`;

const Holder = tiwi.view`
  shrink-0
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
  w-[300px]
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

//
// Component.
//

const Picture: FC<PictureProps> = props => {
  const { way, size, isPhoto } = props;
  const border = borderOf(way, size.d);

  if (isPhoto) {
    // The rim lies over the picture, as it would in the control.
    return (
      <Holder role="none" style={{ w: size.d, h: size.d }}>
        <Photo isDecorative source={PHOTO} fit="cover" style={{ w: size.d, h: size.d }} />
        <Disc role="none" $width={border.width} $white={border.white} style={{ abs: [0, 0, 0, 0] }} />
      </Holder>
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
          {[SIZES[0]!, SETUP, SIGN_IN].map(size => <Picture key={size.d} way={way} size={size} isPhoto />)}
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
            <Picture way={way} size={SIGN_IN} />
            <Name>{NAME}</Name>
          </Over>
        </Scene>
      </Line>
    ))}
  </Page>
);

//
// Entries.
//

export const Border = entry("The border, today and three ways", () => <Ways />, { group: "Components/Avatar", size: [1560, 780], padding: 0 });

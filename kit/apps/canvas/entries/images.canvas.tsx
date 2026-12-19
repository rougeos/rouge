// Images (T252, docs/images.md): the image element's fits and alignments, its formats, a source
// that fails, a picture much larger than it is drawn, rounded corners and a shadow, and an icon at
// scale 1 and 2. The pictures are ours, made by tests/tools/make-pictures.py: a card of 400 by 200
// (red left half, blue right half, a yellow square in the middle), a tall picture (green top
// third, gray below), a house icon, an 8K gradient. Every box is light gray: what shows where the
// picture does not reach, and while it loads, and when it fails.
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { Image, type ImageAlign, type ImageFit } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const FITS: readonly ImageFit[] = ["contain", "cover", "fill", "none"];
const ALIGNS: readonly ImageAlign[] = ["topLeft", "top", "topRight", "left", "center", "right", "bottomLeft", "bottom", "bottomRight"];

/** The test pictures: tests/data/pictures, found from the folder the canvas runs in. */
const PICTURES = (() => {
  for (let d = process.cwd(); ; d = dirname(d)) {
    if (existsSync(join(d, "tests/data/pictures"))) return join(d, "tests/data/pictures");
    if (dirname(d) === d) return join(process.cwd(), "tests/data/pictures");
  }
})();

const picture = (name: string) => ({ path: join(PICTURES, name) });

/** Bytes are held by the array's identity: made once, not at each render. */
const NOT_A_PICTURE = { bytes: new Uint8Array([1, 2, 3, 4]) };

//
// Style.
//

const Page = tiwi.view`
  gap-6
`;

const Grid = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-6
`;

const Cell = tiwi.view`
  gap-2
  items-start
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Heading = tiwi.text`
  text-sm
  font-semibold
`;

const Square = tiwi(Image)`
  w-[140px]
  h-[140px]
  bg-[#d8d8d8]
`;

const Wide = tiwi(Image)`
  w-[240px]
  h-[100px]
  bg-[#d8d8d8]
`;

const Card = tiwi(Image)`
  w-[200px]
  h-[100px]
  bg-[#d8d8d8]
`;

const Large = tiwi(Image)`
  w-[640px]
  aspect-video
  bg-[#d8d8d8]
`;

const Rounded = tiwi(Image)`
  w-[200px]
  h-[100px]
  rounded-xl
  shadow-lg
  bg-[#d8d8d8]
`;

const Icon = tiwi(Image)`
  w-[16px]
  h-[16px]
`;

const Zoomed = tiwi(Image)`
  w-[64px]
  h-[64px]
`;

//
// Component.
//

const Labeled: FC<{ readonly caption: string; readonly children: ReactNode }> = props => {
  const { caption, children } = props;
  return (
    <Cell>
      {children}
      <Caption>{caption}</Caption>
    </Cell>
  );
};

/** A picture that says what happened to it, under it. */
const Reported: FC<{ readonly source: { readonly path: string } | { readonly bytes: Uint8Array }; readonly caption: string }> = props => {
  const { source, caption } = props;
  const [said, setSaid] = useState("loading");

  return (
    <Labeled caption={`${caption}: ${said}`}>
      <Card source={source} label={caption} onLoad={s => setSaid(`shown, ${s.width} by ${s.height}`)} onError={e => setSaid(`failed: ${e.reason}`)} />
    </Labeled>
  );
};

export const Fits = entry("Fits", () => (
  <Page>
    <Heading>The card (2:1) in a square</Heading>
    <Grid>
      {FITS.map(fit => (
        <Labeled key={fit} caption={fit}>
          <Square source={picture("card.png")} fit={fit} label={`The card, ${fit}`} />
        </Labeled>
      ))}
    </Grid>
    <Heading>The tall picture (1:3) in a wide box</Heading>
    <Grid>
      {FITS.map(fit => (
        <Labeled key={fit} caption={fit}>
          <Wide source={picture("tall.png")} fit={fit} label={`The tall picture, ${fit}`} />
        </Labeled>
      ))}
    </Grid>
  </Page>
), { group: "Images", size: "1280x800", padding: 32 });

export const Alignments = entry("Alignments", () => (
  <Page>
    <Heading>contain: where the spare space goes</Heading>
    <Grid>
      {ALIGNS.map(align => (
        <Labeled key={align} caption={align}>
          <Square source={picture("card.png")} fit="contain" align={align} label={`contain, ${align}`} />
        </Labeled>
      ))}
    </Grid>
    <Heading>cover: what is kept</Heading>
    <Grid>
      {ALIGNS.map(align => (
        <Labeled key={align} caption={align}>
          <Square source={picture("card.png")} fit="cover" align={align} label={`cover, ${align}`} />
        </Labeled>
      ))}
    </Grid>
  </Page>
), { group: "Images", size: "1280x1100", padding: 32 });

export const Formats = entry("Formats", () => (
  <Grid>
    {["card.png", "card.jpg", "card.webp", "card.svg"].map(name => (
      <Reported key={name} source={picture(name)} caption={name} />
    ))}
  </Grid>
), { group: "Images", size: "1280x800", padding: 32 });

export const Failures = entry("A source that fails", () => (
  <Grid>
    <Reported source={picture("missing.png")} caption="a missing file" />
    <Reported source={picture("corrupt.png")} caption="a corrupt file" />
    <Reported source={NOT_A_PICTURE} caption="bytes that are no picture" />
  </Grid>
), { group: "Images", size: "1280x800", padding: 32 });

export const LargePicture = entry("A large picture", () => (
  <Page>
    <Reported source={picture("large.png")} caption="7680 by 4320, drawn at 640 by 360" />
    <Large source={picture("large.png")} fit="cover" label="The 8K gradient, covering" />
  </Page>
), { group: "Images", size: "1280x800", padding: 32 });

export const CornersAndShadow = entry("Rounded corners and a shadow", () => (
  <Grid>
    <Labeled caption="cover">
      <Rounded source={picture("card.png")} fit="cover" label="The card, rounded" />
    </Labeled>
    <Labeled caption="contain">
      <Rounded source={picture("card.png")} fit="contain" label="The card, rounded, contained" />
    </Labeled>
    <Labeled caption="none">
      <Rounded source={picture("card.png")} fit="none" label="The card at its own size, rounded" />
    </Labeled>
  </Grid>
), { group: "Images", size: "800x600", background: "sunken", padding: 40 });

export const Icons = entry("An icon at scale 1 and 2", () => (
  <Grid>
    <Labeled caption="16 px file">
      <Icon source={picture("icon-16.png")} isDecorative />
    </Labeled>
    <Labeled caption="32 px file">
      <Icon source={picture("icon-32.png")} isDecorative />
    </Labeled>
    <Labeled caption="SVG">
      <Icon source={picture("icon.svg")} isDecorative />
    </Labeled>
    <Labeled caption="16 px file at 64">
      <Zoomed source={picture("icon-16.png")} isDecorative />
    </Labeled>
    <Labeled caption="32 px file at 64">
      <Zoomed source={picture("icon-32.png")} isDecorative />
    </Labeled>
    <Labeled caption="SVG at 64">
      <Zoomed source={picture("icon.svg")} isDecorative />
    </Labeled>
  </Grid>
), { group: "Images", size: "800x600", padding: 32 });

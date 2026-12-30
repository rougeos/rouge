// What a window still shows after it has rested (test/rest_pictures.py, T2749): a column that scrolls,
// with pictures, an icon, text and a shadow, and a picture just below what is in view. Room
// is left on the right for a pointer that changes nothing. No backdrop blur: with one on screen the
// renderer paints every frame whole, and the fault cannot show.
import type { FC } from "react";
import { file } from "@rouge-kit/icons";
import { Image, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Icon, Row } from "../../src/index.ts";

//
// Constants.
//

const picture = (width: number, height: number) => ({
  bytes: new TextEncoder().encode(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">
    <rect width="${width}" height="${height}" fill="#c0392b"/><circle cx="${width / 2}" cy="${height / 2}" r="${height / 3}" fill="#2355c3"/>
  </svg>`),
});
// Over 512 pixels on a side, so that it has a texture of its own on the GPU; and under.
const LARGE = picture(1440, 900);
const SMALL = picture(96, 60);

//
// Style.
//

// Around the column: the window's own scroll alone does not take the renderer's path (T2749).
const Frame = tiwi.view`
  w-full
  h-full
  flex-row
`;

const Page = tiwi.scroll`
  flex-col
  w-full
  h-full
  gap-2
  p-3
  bg-surface-1
`;

const Line = tiwi(Row)`
  shrink-0
  gap-3
`;

const Gap = tiwi.view`
  shrink-0
  h-[120px]
`;

const Large = tiwi(Image)`
  w-[280px]
  h-[175px]
`;

const Small = tiwi(Image)`
  w-[96px]
  h-[60px]
`;

const Mark = tiwi.view`
  w-[40px]
  h-[40px]
  items-center
  justify-center
`;

const Raised = tiwi.view`
  w-[60px]
  h-[40px]
  rounded-md
  bg-surface-2
  shadow-lg
`;

const Words = tiwi.text`
  font-semibold
`;

//
// Component.
//

const App: FC = () => (
  <Frame>
    <Page>
      <Line>
        <Large testID="large" source={LARGE} label="Large" />
        <Small testID="small" source={SMALL} label="Small" />
      </Line>
      <Line>
        <Mark testID="icon">
          <Icon icon={file} />
        </Mark>
        <Words testID="words">A line of text that stays</Words>
          <Raised testID="shadow" />
      </Line>
      <Gap />
      <Line>
        <Large testID="below" source={LARGE} label="Below" />
      </Line>
      <Gap />
      <Gap />
    </Page>
  </Frame>
);
render(<App />);

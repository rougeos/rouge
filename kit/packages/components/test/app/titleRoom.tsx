// Where a window frame's title stands in its bar at several widths (test/title_room.py; T2024):
// windows narrow enough to move or cut a title and wide enough to center it, with the controls at
// the start and at the end, and one as an app's own window.
import type { FC } from "react";
import { WindowFrame } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const TITLES = { emoji: "Emoji", documents: "Documents", long: "Quarterly planning notes for review" };
const WIDTHS = [160, 200, 300, 400];

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  items-start
  gap-4
  p-4
  w-full
  h-full
`;

const Column = tiwi.view`
  flex
  flex-col
  items-start
  gap-1
  shrink-0
`;

const Own = tiwi.view`
  w-[160px]
  h-[52px]
`;

const OwnWide = tiwi(Own)`
  w-[400px]
`;

//
// Component.
//

const TitleRoom: FC = () => (
  <Page>
    <Column>
      {WIDTHS.map(w => <WindowFrame key={w} testID={`emoji-${w}`} title={TITLES.emoji} width={w} height={52} />)}
      {WIDTHS.map(w => <WindowFrame key={w} testID={`documents-${w}`} title={TITLES.documents} width={w} height={52} />)}
    </Column>
    <Column>
      <WindowFrame testID="long-315" title={TITLES.long} width={315} height={52} />
      <WindowFrame testID="long-200" title={TITLES.long} width={200} height={52} />
      <WindowFrame testID="long-480" title={TITLES.long} width={480} height={52} />
      <WindowFrame testID="end-160" title={TITLES.documents} width={160} height={52} controls="end" />
      <WindowFrame testID="end-200" title={TITLES.documents} width={200} height={52} controls="end" />
      <WindowFrame testID="end-400" title={TITLES.documents} width={400} height={52} controls="end" />
      <Own>
        <WindowFrame testID="own-160" title={TITLES.documents} isAppWindow />
      </Own>
      <OwnWide>
        <WindowFrame testID="own-400" title={TITLES.documents} isAppWindow />
      </OwnWide>
    </Column>
  </Page>
);

render(<TitleRoom />);

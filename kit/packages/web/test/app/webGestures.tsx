// One web view over the whole window, for measuring what a page is given of a gesture (test/web_gestures.html).
import type { FC } from "react";
import { Column } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { WebView } from "../../src/index.ts";

//
// Constants.
//

const START = process.env.WEB_START ?? "stand-in:shown";

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
`;

const View = tiwi(WebView)`
  w-full
  flex-1
`;

//
// Component.
//

const Gestures: FC = () => (
  <Page>
    <View src={START} />
  </Page>
);

render(<Gestures />, { title: "gestures", width: 900, height: 700 });

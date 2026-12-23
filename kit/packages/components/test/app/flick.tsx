// A list long enough for any flick's glide (test/flick.py, T404): one scroller filling the window
// over 200,000 points of content, so that no glide reaches its end. The check reads how far a
// flick moved it from the content's top in the inspect tree (`flick-content`).
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  bg-surface-1
`;

const Scroller = tiwi.scroll`
  grow
  min-h-0
  w-full
`;

const Content = tiwi.view`
  w-full
  h-[200000px]
  shrink-0
  bg-surface-2
`;

//
// Component.
//

const App: FC = () => (
  <Page>
    <Scroller testID="flick-scroll">
      <Content testID="flick-content" />
    </Scroller>
  </Page>
);

render(<App />);

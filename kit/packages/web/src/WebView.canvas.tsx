// WebView: what it shows over a page that stopped, and over one whose engine does not answer. No engine
// runs here, so the page under it is empty.
import { entry } from "@rouge-kit/canvas";
import { Preview, Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { WebViewNotice } from "./webViewNotice.tsx";

//
// Style.
//

const Sample = tiwi(Row)`
  gap-4
`;

const Page = tiwi.view`
  relative
  w-80
  h-48
  overflow-hidden
  rounded-lg
  bg-canvas
`;

//
// Entries.
//

export const WebViewNotices = entry("Web view, stopped", () => (
  <Preview>
    <Sample>
      <Page>
        <WebViewNotice isStopped testID="stopped" onReload={() => {}} />
      </Page>
      <Page>
        <WebViewNotice isStopped={false} testID="silent" onReload={() => {}} />
      </Page>
    </Sample>
  </Preview>
), { group: "Components/Web view", size: "content" });

// What `WebView` shows of a page that the app holds (webView.tsx): its surface, while this view is the one
// that has the page, and the notice over it.
import { useEffect, useLayoutEffect, useState, useSyncExternalStore, type FC } from "react";
import { t, type Text } from "@rouge-kit/intl";
import type { CompiledStyle } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { OwnWebPage, WebPage } from "./openWebPage.ts";
import { useWebState } from "./useWebState.ts";
import { WebViewNotice } from "./webViewNotice.tsx";

//
// Props.
//

export interface PageViewProps {
  /** The page to show. One page is in one view at a time: of two, the newer has it. */
  readonly page: WebPage;
  /** Whether a sideways stroke of two fingers that nothing in the page can use goes on to what is around the
   *  view, as a stroke beside the page does: for a swipe back and forward (docs/web-view.md). */
  readonly hasFreeStrokes?: boolean;
  /** The accessible name. Default "Web page". */
  readonly label?: Text;
  /** By default the view fills its parent (`w-full h-full`): put it in a box of the size wanted. */
  readonly className?: string;
  /** Inline style, merged after `className` (the same properties). */
  readonly style?: CompiledStyle;
  readonly testID?: string;
}

//
// Style.
//

const Frame = tiwi.view`
  relative
  w-full
  h-full
  overflow-hidden
`;

//
// Component.
//

export const PageView: FC<PageViewProps> = props => {
  const { page, hasFreeStrokes, label = t`Web page`, className, style, testID } = props;
  const { subscribe, claim, viewer, source } = page as OwnWebPage;
  const [own] = useState(() => ({}));
  const isShowing = useSyncExternalStore(subscribe, () => viewer() === own);
  const { life, isAnswering } = useWebState(page);

  useLayoutEffect(() => claim(own), [claim, own]);

  // The view that shows the page says how its strokes go, again when it gets the page back.
  useEffect(() => {
    if (isShowing) {
      (page as OwnWebPage).setFreeStrokes(!!hasFreeStrokes);
    }
  }, [page, isShowing, hasFreeStrokes]);

  return (
    <Frame className={className} style={style}>
      {isShowing && source !== undefined && life !== "closed" ? (
        <surface key={source} source={source} focusable aria-label={label} testID={testID} style={{ w: "full", h: "full" }} />
      ) : undefined}
      {isShowing && (life === "crashed" || !isAnswering) ? (
        <WebViewNotice isStopped={life === "crashed"} testID={testID && `${testID}-notice`} onReload={() => page.reload()} />
      ) : undefined}
    </Frame>
  );
};

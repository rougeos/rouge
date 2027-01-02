// A small browser: an address, Back, Forward and Reload over a real web page, which two fingers
// sideways take back and forward (docs/proposals/back-swipe.md; the looks are those of T973,
// back-swipe/). The stroke goes to the page first: what it has no use for reaches the area around the
// view (`hasFreeStrokes`, docs/web-view.md), as a stroke beside the page does.
import { useRef, useState, type FC } from "react";
import { tapOnSwipeArm, type HostNode } from "@rouge-kit/react";
import { t } from "@rouge-kit/intl";
import { chevronLeft, chevronRight, rotateCw } from "@rouge-kit/icons";
import { IconButton, JoinedButtons, TextInput, Toolbar, WindowContent, WindowFrame } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { WebView, type WebViewHandle, type WebViewState } from "@rouge-kit/web";
import { SwipeArrow } from "../back-swipe/swipeArrow.tsx";
import { SwipeTab } from "../back-swipe/swipeTab.tsx";
import { useSwipe, type SwipeValues, type SwipeWay } from "../back-swipe/useSwipe.ts";
import { shownAddress, START_PAGE, typedAddress } from "./pageAddress.ts";

//
// Types.
//

export type ArrowShape = "round" | "tab";

//
// Constants.
//

/** T973's values: how far, and how quick. */
const VALUES: SwipeValues = { distance: 120, quickDistance: 40, quickSpeed: 600 };

/** The arrow's own size, in either shape. */
const ARROW = 28;

/** How far the tab comes out of the edge. */
const TAB = 48;

const START: WebViewState = { url: START_PAGE, title: "", isLoading: true, canGoBack: false, canGoForward: false };

//
// Props.
//

interface BrowserWindowProps {
  readonly arrowShape: ArrowShape;
  readonly width: number;
  readonly height: number;
}

//
// Style.
//

// Takes the swipes. The strips at the page's sides are places beside the page to swipe on.
const Area = tiwi.view`
  relative
  w-full
  h-full
  px-8
  overflow-hidden
  bg-fill-2
`;

const Page = tiwi.view`
  w-full
  h-full
  bg-window-content
`;

const Address = tiwi.view`
  grow
`;

//
// Component.
//

export const BrowserWindow: FC<BrowserWindowProps> = props => {
  const { arrowShape, width, height } = props;
  const page = useRef<WebViewHandle>(null);
  const [state, setState] = useState(START);
  // What is typed in the field, until the page is at another address.
  const [typed, setTyped] = useState<{ readonly text: string; readonly at: string }>();
  const { url, title, canGoBack, canGoForward } = state;
  const address = typed?.at === url ? typed.text : shownAddress(url);

  const step = (way: SwipeWay) => (way < 0 ? page.current?.back() : page.current?.forward());
  // Where the swipes are heard: the tap is for its window.
  const area = useRef<HostNode>(null);
  const { swipe, onSwipe } = useSwipe(VALUES, (way, hasCounted) => {
    if (hasCounted) {
      step(way);
    }
  }, () => area.current && tapOnSwipeArm(area.current));

  return (
    <WindowFrame
      title={title || t`Web page`}
      layout="unified"
      width={width}
      height={height}
      testID="browser"
      toolbar={(
        <Toolbar>
          <JoinedButtons label={t`Navigation`}>
            <IconButton icon={chevronLeft} label={t`Back`} isDisabled={!canGoBack} onPress={() => step(-1)} testID="browser-back" />
            <IconButton icon={chevronRight} label={t`Forward`} isDisabled={!canGoForward} onPress={() => step(1)} testID="browser-forward" />
          </JoinedButtons>
          <IconButton icon={rotateCw} label={t`Reload`} onPress={() => page.current?.reload()} testID="browser-reload" />
          <Address role="none">
            <TextInput
              label={t`Address`}
              variant="light"
              value={address}
              spelling="off"
              testID="browser-address"
              onChange={text => setTyped({ text, at: url })}
              onSubmit={text => {
                setTyped(undefined);
                page.current?.navigate(typedAddress(text));
              }}
            />
          </Address>
        </Toolbar>
      )}
    >
      <WindowContent isAlone>
        <Area
          ref={area}
          role="none"
          swipe={canGoBack && canGoForward ? "both" : canGoBack ? "back" : canGoForward ? "forward" : undefined}
          onSwipe={onSwipe}
          testID="browser-area"
        >
          <Page role="none">
            <WebView ref={page} src={START_PAGE} hasFreeStrokes testID="browser-page" onStateChange={setState} />
          </Page>
          {[-1 as const, 1 as const].map(way => (arrowShape === "tab"
            ? <SwipeTab key={`tab-${way}`} way={way} swipe={swipe} distance={VALUES.distance} width={TAB} size={ARROW} testID={`browser-tab-${way < 0 ? "back" : "forward"}`} />
            : <SwipeArrow key={`round-${way}`} way={way} swipe={swipe} distance={VALUES.distance} size={ARROW} />
          ))}
        </Area>
      </WindowContent>
    </WindowFrame>
  );
};

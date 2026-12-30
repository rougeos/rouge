// WebView: a web page (docs/web-view.md). A web engine draws it in processes of its own, and it is shown
// in a surface, an element of ours like any other: laid out, clipped, faded and animated, with our
// elements above it. Pointer, wheel and keys over it go to the page.
//
// Given a `page`, it shows that page, which lives on without it. Given a `src`, it has a page of its own for
// as long as it is there.
//
// A page that stopped, or whose engine does not answer, keeps its last picture under a notice with the
// way back (webViewNotice.tsx). The keyboard is the app's again meanwhile, so Tab reaches that button.
//
// Needs the native module built with its `web` feature (crates/node-host).
import type { FC } from "react";
import { AddressView, type AddressViewProps } from "./addressView.tsx";
import { PageView, type PageViewProps } from "./pageView.tsx";

//
// Props.
//

/** One of the two: the `page` to show, or the `src` of a page of the view's own. */
export type WebViewProps =
  | (PageViewProps & { readonly [K in Exclude<keyof AddressViewProps, keyof PageViewProps>]?: undefined })
  | (AddressViewProps & { readonly page?: undefined });

//
// Component.
//

export const WebView: FC<WebViewProps> = props => {
  const { page, src, profile, isTransparent, hasFreeStrokes, ref, onStateChange, onFirstFrame, onLoadError, label, className, style, testID } = props;

  return page === undefined ? (
    <AddressView
      src={src}
      profile={profile}
      isTransparent={isTransparent}
      hasFreeStrokes={hasFreeStrokes}
      ref={ref}
      onStateChange={onStateChange}
      onFirstFrame={onFirstFrame}
      onLoadError={onLoadError}
      label={label}
      className={className}
      style={style}
      testID={testID}
    />
  ) : (
    <PageView page={page} hasFreeStrokes={hasFreeStrokes} label={label} className={className} style={style} testID={testID} />
  );
};

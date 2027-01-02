// The entry of pinch_zoom.py (T3229): a page that is slow to draw anew, since it makes its pictures in
// its render, and that says how often it was drawn.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Row } from "@rouge-kit/components";
import { Image } from "@rouge-kit/react";
import { drawOwnSvg } from "@rouge-kit/react/own-svg";

//
// Constants.
//

const SIDE = 144;
const DRAWING = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><defs><radialGradient id="g"><stop stop-color="#fa0"/><stop offset="1" stop-color="#06c"/></radialGradient></defs><circle cx="4" cy="4" r="4" fill="url(#g)"/></svg>`;

let draws = 0;

//
// Component.
//

const Page: FC = () => {
  draws += 1;

  return (
    <Column role="none" className="gap-2 p-6">
      <text testID="pinch-draws">{String(draws)}</text>
      {[0, 1].map(row => (
        <Row key={row} role="none" className="gap-2">
          {[0, 1, 2].map(i => <Image key={i} source={{ pixels: drawOwnSvg(DRAWING, SIDE * 2) }} isDecorative style={{ w: SIDE, h: SIDE }} />)}
        </Row>
      ))}
    </Column>
  );
};

//
// Entries.
//

export const Pictures = entry("Pinch pictures", () => <Page />, { size: "content" });

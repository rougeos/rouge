// A page that loads lights the address up from its start, and a sheen goes over the lit part. How far
// it is can only be guessed: the web view says that a page loads, and not how much of it is there.
// It lies under the address, which stays as readable, and fades once the page is there.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

/** The sheen's width, as a share of the lit part. */
const SHEEN = 0.4;
/** How far it goes in a period, as a share of the lit part: across it, and then a rest. */
const TRAVEL = 2.5;
/** Two of them, so that one begins where the other ends, and halfway both are outside: that is where
 *  the renderer holds a loop with reduced motion. */
const LOOP = { k: "slide", p: 2.4, to: [TRAVEL / SHEEN, 0], linear: true };
const START = (1 - SHEEN) / 2;
const FIRST = { abs: [`${START * 100}%`, 0], w: `${SHEEN * 100}%`, loop: LOOP };
const SECOND = { abs: [`${(START - TRAVEL) * 100}%`, 0], w: `${SHEEN * 100}%`, loop: LOOP };

//
// Props.
//

interface LoadingLightProps {
  /** 0 to 1, a guess. */
  readonly share: number;
}

//
// Style.
//

const Clip = tiwi.view`
  absolute
  top-0
  bottom-0
  start-0
  end-0
  overflow-hidden
  rounded-md
  corner-continuous
  enter-fade
  exit-fade
`;

const Lit = tiwi.view`
  absolute
  top-0
  bottom-0
  start-0
  overflow-hidden
  bg-linear-to-r
  from-accent/20
  via-accent/70
  via-75%
  to-accent/0
`;

const Sheen = tiwi.view`
  absolute
  h-full
  bg-linear-to-r
  from-white/0
  via-white/70
  to-white/0
  dark:via-white/30
`;

const Edge = tiwi.view`
  absolute
  bottom-0
  start-0
  end-0
  h-0.5
  bg-linear-to-r
  from-accent/30
  via-accent
  via-80%
  to-accent/0
`;

//
// Component.
//

export const LoadingLight: FC<LoadingLightProps> = props => {
  const { share } = props;

  return (
    <Clip role="none">
      <Lit role="none" style={{ w: `${share * 100}%`, motion: { d: 0.6, e: [0.2, 0, 0.2, 1] } }}>
        <Sheen role="none" style={FIRST} />
        <Sheen role="none" style={SECOND} />
        <Edge role="none" />
      </Lit>
    </Clip>
  );
};

// Shadows: inside a box (T490, a trial that never lands): each shadow token on a box, by where the
// box's fill is, over one flat ground. test/shadows-inside.mjs reads the inside of each.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";

export const TOKENS = ["menu", "floating", "dialog", "window", "window-inactive"] as const;
export const HOWS = ["none", "own", "blur", "under", "opaque", "opaque-none"] as const;

const Grounds = tiwi.view`
  flex
  flex-col
  bg-[#8090a0]
`;

const Line = tiwi.view`
  flex
  flex-row
`;

const Cell = tiwi.view`
  w-[320px]
  h-[210px]
  ps-[80px]
  pt-[50px]
  overflow-hidden
`;

const Outer = tiwi.view`
  w-[160px]
  h-[110px]
  rounded-window
  corner-continuous

  ${{
    token: {
      menu: "shadow-menu",
      floating: "shadow-floating",
      dialog: "shadow-dialog",
      window: "shadow-window",
      "window-inactive": "shadow-window-inactive",
      none: "",
    },
    fill: {
      none: "",
      material: "bg-material",
      blur: "bg-material backdrop-material",
    },
  }}
`;

const Inner = tiwi.view`
  w-full
  h-full
  rounded-window
  corner-continuous

  ${{
    fill: {
      material: "bg-material",
      opaque: "bg-chrome",
    },
  }}
`;

interface CaseProps {
  readonly token: (typeof TOKENS)[number];
  readonly how: (typeof HOWS)[number];
}

const Case: FC<CaseProps> = props => {
  const { token, how } = props;
  const isOwn = how === "own" || how === "blur";
  const hasShadow = how !== "none" && how !== "opaque-none";

  return (
    <Cell>
      <Outer $token={hasShadow ? token : "none"} $fill={how === "own" ? "material" : how === "blur" ? "blur" : "none"} testID={`si-${token}-${how}`}>
        {isOwn ? undefined : <Inner $fill={how.startsWith("opaque") ? "opaque" : "material"} />}
      </Outer>
    </Cell>
  );
};

export const ShadowsInside = entry("Shadows: inside a box", () => (
  <Grounds>
    {TOKENS.map((token) => <Line key={token}>{HOWS.map((how) => <Case key={how} token={token} how={how} />)}</Line>)}
  </Grounds>
), { group: "Lab/Fixtures", size: "content" });

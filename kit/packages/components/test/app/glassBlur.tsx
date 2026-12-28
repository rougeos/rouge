// A card on the material, held part way through its standard exit with a blur (test/glass_blur.py):
// a press on `gb-<ground>` puts another ground behind the same cards.
import { useState, type FC, type ReactNode } from "react";
import { render } from "@rouge-kit/react";
import { Pressable, Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const GROUNDS = ["flat", "end", "stripes"] as const;
const STRIPES = Array.from({ length: 16 }, (_, i) => i);
const HELD = { opacity: 0.5, blur: 8 };
const HALF = { opacity: 0.5 };

//
// Style.
//

const Page = tiwi.view`
  relative
  w-full
  h-full
  bg-[#b9cdf0]
`;

// Without a color of its own, so that the material's saturation changes nothing.
const Gray = tiwi.view`
  absolute
  inset-0
  bg-[#8c8c8c]
`;

// What begins 8 pt after the cards' end side, as beside a banner.
const Beyond = tiwi.view`
  absolute
  left-[408px]
  top-0
  w-[232px]
  h-full
  bg-[#ececec]
`;

const Stripe = tiwi.view`
  w-[20px]
  h-full
  bg-[#e07030]
`;

const Buttons = tiwi(Row)`
  absolute
  left-0
  top-0
`;

const Choice = tiwi(Pressable)`
  w-6
  h-3
`;

const Card = tiwi.view`
  w-[240px]
  h-[56px]
  bg-material
  rounded-2xl
  corner-continuous

  ${{
    glass: "backdrop-material",
  }}
`;

const Around = tiwi.view`
  w-[240px]
  h-[56px]
`;

// The glass alone, drawn in from the card's sides by once or twice the blur: what a repair that
// moves the glass's outline under the tint would look like.
const Inside = tiwi.view`
  backdrop-material
  rounded-lg
  corner-continuous
`;

//
// Component.
//

const Ground: FC<{ readonly name: string }> = props => {
  const { name } = props;
  if (name === "end") return <><Gray /><Beyond /></>;
  if (name === "stripes") return <>{STRIPES.map(i => <Stripe key={i} style={{ abs: [i * 40, 0] }} />)}</>;
  return null;
};

const App: FC = () => {
  const [ground, setGround] = useState<string>("flat");
  const at = (row: number): { abs: [number, number] } => ({ abs: [160, 60 + row * 140] });
  const cards: ReactNode = (
    <>
      <Card testID="gb-rest" $glass style={at(0)} />
      <Card testID="gb-plain" style={{ ...at(1), ...HELD }} />
      <Card testID="gb-glass" $glass style={{ ...at(2), ...HELD }} />
      <Around style={{ ...at(3), ...HALF }}><Inside style={{ abs: [8, 8], w: 224, h: 40 }} /></Around>
      <Card testID="gb-once" style={{ ...at(3), ...HELD }} />
      <Around style={{ ...at(4), ...HALF }}><Inside style={{ abs: [16, 16], w: 208, h: 24 }} /></Around>
      <Card testID="gb-twice" style={{ ...at(4), ...HELD }} />
    </>
  );
  return (
    <Page>
      <Ground name={ground} />
      {cards}
      <Buttons>{GROUNDS.map(name => <Choice key={name} testID={`gb-${name}`} onPress={() => setGround(name)} />)}</Buttons>
    </Page>
  );
};

render(<App />);

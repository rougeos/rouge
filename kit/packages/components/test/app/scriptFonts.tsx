// A Thai and a Korean line drawn off screen at scale 2, at 400 and 600, for the check that they are
// drawn from our own files on a Mac (test/script_fonts_mac.py, T1364). The window is there only
// because a picture's text is set with a started app's fonts (docs/pictures.md). The pictures' raw
// pixels go to SCRIPT_FONTS_OUT, then the app waits to be ended.
import { renameSync, writeFileSync } from "node:fs";
import { useEffect, type FC } from "react";
import { render, renderPicture } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import PROBE from "../../../../tests/tools/font-probe/lines.json";

//
// Constants.
//

const OUT = process.env.SCRIPT_FONTS_OUT ?? "";
const WEIGHTS = [
  ["normal", 400],
  ["semibold", 600],
] as const;

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  items-center
  w-full
  h-full
  bg-white
`;

const Sample = tiwi.text`
  text-xl
  text-black

  ${{
    weight: {
      normal: `font-normal`,
      semibold: `font-semibold`,
    },
  }}
`;

//
// Component.
//

const App: FC = () => {
  useEffect(() => {
    const draw = async () => {
      const pictures: Record<string, object> = {};
      for (const line of PROBE.lines.filter(line => line.key === "th" || line.key === "ko")) {
        for (const [weight, value] of WEIGHTS) {
          const picture = await renderPicture(
            <Page>
              <Sample $weight={weight}>{line.text}</Sample>
            </Page>,
            { width: 240, height: 40, scale: 2 },
          );
          pictures[`${line.key}-${value}`] = { width: picture.width, pixels: Buffer.from(picture.pixels).toString("base64") };
        }
      }
      writeFileSync(`${OUT}.part`, JSON.stringify(pictures));
      renameSync(`${OUT}.part`, OUT);
    };
    void draw();
  }, []);

  return <Page />;
};

render(<App />);

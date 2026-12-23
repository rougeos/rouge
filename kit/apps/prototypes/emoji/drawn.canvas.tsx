// The rows the pictures of the sizes' comparison are cut from (T131; sizes.canvas.tsx): a dev-only
// trial on its branch, not to land as it is. Drawn off-screen at 2x once for each font, whose
// images are 48 px, 64 px or made at the text's own size.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";

//
// Constants.
//

const TEXT = "Aa 😀😂🥰🤔👍🏽👩‍💻🐶🍕🚗🎁❤️✅🇫🇷1️⃣ xy";

//
// Style.
//

const Layout = tiwi(Column)`
  gap-4
  items-start
`;

const Line = tiwi.text`
  text-primary

  ${{
    size: {
      pt13: "text-[13px]",
      pt14: "text-[14px]",
      pt16: "text-[16px]",
    },
  }}
`;

//
// Entries.
//

export const Drawn = entry("Emoji sizes, as drawn from one font", () => (
  <Layout>
    <Line $size="pt13" testID="size-13">{TEXT}</Line>
    <Line $size="pt14" testID="size-14">{TEXT}</Line>
    <Line $size="pt16" testID="size-16">{TEXT}</Line>
  </Layout>
), { group: "Prototypes/Emoji sizes", size: "content" });

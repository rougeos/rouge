// Whether emoji take the text's opacity (T131): a dev-only trial on its branch, not to land as it
// is. Today they do: primary text is 90% opaque and secondary text 58%, and so are the emoji in it.
// The opaque lines use the solid text colors, so their letters look the same and only the emoji
// change. Drawn live by our renderer, from the font the switch names.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import { Tr } from "@rouge-kit/intl";
import { EmojiTrial } from "./emojiTrial.tsx";
import { OpacityRow } from "./opacityRow.tsx";

//
// Constants.
//

const LINE = "Lunch is on Thursday 😀😂🥰🤔👍🏽👩‍💻🐶🍕🚗🎁❤️✅🇫🇷1️⃣ see you there";

//
// Style.
//

const Section = tiwi(Column)`
  gap-5
`;

const Heading = tiwi.text`
  text-base
  font-semibold
  text-primary
`;

//
// Entries.
//

export const Opacity = entry("Emoji: at the text's opacity, or fully opaque", () => (
  <EmojiTrial>
    <Section>
      <Heading><Tr>Primary text: labels and content</Tr></Heading>
      <OpacityRow tone="primary" title={<Tr>Emoji at 90%</Tr>} detail={<Tr>Today: the text's own opacity</Tr>}>{LINE}</OpacityRow>
      <OpacityRow tone="primarySolid" title={<Tr>Emoji at 100%</Tr>} detail={<Tr>Fully opaque</Tr>}>{LINE}</OpacityRow>
    </Section>
    <Section>
      <Heading><Tr>Secondary text: supporting text</Tr></Heading>
      <OpacityRow tone="secondary" title={<Tr>Emoji at 58%</Tr>} detail={<Tr>Today: the text's own opacity</Tr>}>{LINE}</OpacityRow>
      <OpacityRow tone="secondarySolid" title={<Tr>Emoji at 100%</Tr>} detail={<Tr>Fully opaque</Tr>}>{LINE}</OpacityRow>
    </Section>
  </EmojiTrial>
), { group: "Prototypes/Emoji", size: "content" });

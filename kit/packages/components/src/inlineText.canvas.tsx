// A text element inside a text element is a run of the same paragraph
// (kit/docs/proposals/inline-text.md): styled words, a link and an icon inside one sentence that
// wraps and truncates as one text. Shown at three widths, cut to one line and to two, with the
// link focused from the keyboard (on one line and wrapped across two) and pressed, and the
// choice of the link's look under the pointer (the knob `linkHover`: none, the rule, or the
// secondary ink the design once named).
import type { FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Row } from "./row.tsx";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import { Link } from "./link.tsx";
import { Preview, type ForcedState } from "./preview.tsx";

//
// Constants.
//

const WIDTHS = ["320", "200", "120"] as const;

/** The secondary ink (`--text-color-secondary` in kit/design/theme.css), for the hover compare
 *  only: no class sets a colour under the pointer, by design (D63). */
const SECONDARY = { l: "#00000094", d: "#ffffff94" };

//
// Props.
//

interface SentenceProps {
  readonly isLinkFocused?: boolean;
  readonly isHoverSecondary: boolean;
}

//
// Style.
//

const Stage = tiwi(Column)`
  gap-6
  p-6
`;

const Cases = tiwi(Row)`
  items-start
  gap-8
`;

const Case = tiwi(Column)`
  gap-1.5
`;

const Caption = tiwi.text`
  text-xs
  text-tertiary
`;

const Hint = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
`;

const Cut = tiwi.text`
  text-sm
  text-secondary
  truncate
`;

const Clamped = tiwi(Hint)`
  line-clamp-2
`;

const Key = tiwi.text`
  font-semibold
  text-primary
`;

const Aside = tiwi.text`
  italic
`;

const Code = tiwi.text`
  font-mono
  text-primary
`;

const Big = tiwi.text`
  text-lg
  text-primary
`;

const Marked = tiwi.text`
  underline
  text-danger
`;

const HoverLink = tiwi.text`
  text-primary
  underline
  active:text-secondary
  focus-visible:ring-2
  ring-focus-ring
`;

const Width = tiwi.view`
  shrink-0

  ${{
    w: {
      "320": `w-[320px]`,
      "260": `w-[260px]`,
      "200": `w-[200px]`,
      "150": `w-[150px]`,
      "120": `w-[120px]`,
    },
  }}
`;

//
// Component.
//

const Sentence: FC<SentenceProps> = props => {
  const { isLinkFocused, isHoverSecondary } = props;
  const linkState: ForcedState[] | undefined = isLinkFocused ? ["focus"] : undefined;

  return (
    <>
      Press <Key>Return</Key> to save <Aside>(or</Aside> <Code>⌘S</Code>), or{" "}
      {isHoverSecondary ? (
        <HoverLink role="link" style={{ hover: { color: SECONDARY } }} forceState={isLinkFocused ? ["focus"] : undefined} onPress={() => {}}>read the help</HoverLink>
      ) : (
        <Link forceState={linkState} onPress={() => {}}>read the help</Link>
      )}
      . Tap <Icon icon={icons.share} label="Share" /> to share, <Big>big</Big> or <Marked>marked</Marked>.
    </>
  );
};

export const InlineRuns = entry("Text: inline runs", () => {
  const k = useKnobs({ linkHover: knob("none", ["none", "secondary"]) });
  const isHoverSecondary = k.linkHover === "secondary";

  return (
    <Preview>
      <Stage>
        <Cases>
          {WIDTHS.map(w => (
            <Case key={w}>
              <Caption>{`Wrapping at ${w} pt`}</Caption>
              <Width $w={w}>
                <Hint testID={`runs-${w}`}><Sentence isHoverSecondary={isHoverSecondary} /></Hint>
              </Width>
            </Case>
          ))}
        </Cases>
        <Cases>
          <Case>
            <Caption>Truncated to one line</Caption>
            <Width $w="260">
              <Cut testID="runs-truncate"><Sentence isHoverSecondary={isHoverSecondary} /></Cut>
            </Width>
          </Case>
          <Case>
            <Caption>Clamped to two lines</Caption>
            <Width $w="260">
              <Clamped testID="runs-clamp"><Sentence isHoverSecondary={isHoverSecondary} /></Clamped>
            </Width>
          </Case>
        </Cases>
        <Cases>
          <Case>
            <Caption>The link focused from the keyboard</Caption>
            <Width $w="320">
              <Hint testID="runs-focus"><Sentence isLinkFocused isHoverSecondary={isHoverSecondary} /></Hint>
            </Width>
          </Case>
          <Case>
            <Caption>Focused, wrapped across two lines</Caption>
            <Width $w="150">
              <Hint testID="runs-focus-wrapped">Press Return, or <Link forceState={["focus"]} onPress={() => {}}>read the whole help page</Link> first.</Hint>
            </Width>
          </Case>
          <Case>
            <Caption>Focused, the two lines apart sideways</Caption>
            <Width $w="320">
              <Hint testID="ring-apart">Press Return to save, or <Link forceState={["focus"]} onPress={() => {}}>read{"\n"}help</Link>.</Hint>
            </Width>
          </Case>
          <Case>
            <Caption>Focused, three lines</Caption>
            <Width $w="320">
              <Hint testID="ring-three">
                Please <Link forceState={["focus"]} onPress={() => {}}>read the whole of the{"\n"}help page before you write to us about{"\n"}a fault</Link> you found.
              </Hint>
            </Width>
          </Case>
        </Cases>
        <Cases>
          <Case>
            <Caption>Focused, four lines in a narrow column</Caption>
            <Width $w="120">
              <Hint testID="ring-narrow"><Link forceState={["focus"]} onPress={() => {}}>read the whole{"\n"}help page{"\n"}before you{"\n"}write</Link></Hint>
            </Width>
          </Case>
          <Case>
            <Caption>Two focused links side by side</Caption>
            <Width $w="320">
              <Hint testID="ring-beside">
                See <Link forceState={["focus"]} onPress={() => {}}>the whole help{"\n"}page</Link> <Link forceState={["focus"]} onPress={() => {}}>and the list of{"\n"}changes</Link>.
              </Hint>
            </Width>
          </Case>
          <Case>
            <Caption>Focused, right to left</Caption>
            <Width $w="320">
              <Hint testID="ring-rtl">
                אפשר <Link forceState={["focus"]} onPress={() => {}}>לקרוא את כל דף{"\n"}העזרה המלא לפני הכתיבה</Link>.
              </Hint>
            </Width>
          </Case>
          <Case>
            <Caption>Pressed</Caption>
            <Width $w="200">
              <Hint testID="runs-press">Or <Link forceState={["press"]} onPress={() => {}}>read the help</Link>.</Hint>
            </Width>
          </Case>
          <Case>
            <Caption>Disabled</Caption>
            <Width $w="200">
              <Hint testID="runs-disabled">Or <Link isDisabled onPress={() => {}}>read the help</Link>.</Hint>
            </Width>
          </Case>
        </Cases>
      </Stage>
    </Preview>
  );
}, { group: "Components/Text", size: "content" });

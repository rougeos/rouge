// One message of the emoji trial's conversation (T131), a dev-only trial on its branch, not to
// land as it is: in a bubble, or, when it is only one to three emoji, large and without one, as
// messaging apps draw them. The bubble's look is the Messages prototype's.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "@rouge-kit/components";

//
// Props.
//

interface EmojiBubbleProps {
  readonly text: string;
  readonly isMine: boolean;
  readonly isEmojiOnly: boolean;
}

//
// Style.
//

const Layout = tiwi(Row)`
  w-full

  ${{
    side: {
      mine: "justify-end",
      theirs: "justify-start",
    },
  }}
`;

const Bubble = tiwi.view`
  max-w-[420px]
  min-w-0
  shrink
  px-3
  py-1.5
  rounded-[18px]
  corner-continuous

  ${{
    side: {
      mine: `
        bg-accent/30
        dark:bg-accent/60
      `,
      theirs: "bg-fill-2",
    },
  }}
`;

const BubbleText = tiwi.text`
  whitespace-normal
  text-primary
`;

const Large = tiwi.text`
  text-[40px]
  text-primary
`;

//
// Component.
//

export const EmojiBubble: FC<EmojiBubbleProps> = props => {
  const { text, isMine, isEmojiOnly } = props;
  const side = isMine ? "mine" : "theirs";

  return (
    <Layout $side={side}>
      {isEmojiOnly ? (
        <Large>{text}</Large>
      ) : (
        <Bubble $side={side}>
          <BubbleText>{text}</BubbleText>
        </Bubble>
      )}
    </Layout>
  );
};

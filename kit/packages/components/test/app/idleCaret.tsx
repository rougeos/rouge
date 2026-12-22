// A focused field at rest, beside a header with a backdrop blur (test/idle_caret.py; T476): the
// parts of Messages that made each of its caret's blink steps cost a whole blur. A column of 60
// bubbles, a header over its top with a 12 pt backdrop blur, and a field under the column; a
// second column beside it with a field of its own (IDLE_BUBBLES sets how many bubbles). By IDLE_FOCUS the focus starts in the field
// under the blurred column ("near") or in the other column ("far"); IDLE_BLUR=0 drops the blur;
// IDLE_CARD=1 makes the column a rounded card that clips, as a window card does (WindowContent),
// and IDLE_CARD=2 the same card a little translucent, so that it draws as a layer of its own;
// IDLE_FIELD=area makes the near field a growing text area, as Messages' is.
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { TextArea, TextInput } from "../../src/index.ts";

//
// Constants.
//

const FOCUS = process.env.IDLE_FOCUS ?? "near";
const HAS_BLUR = process.env.IDLE_BLUR !== "0";
const CARD = process.env.IDLE_CARD ?? "0";
const IS_AREA = process.env.IDLE_FIELD === "area";
const BUBBLES = Array.from({ length: Number(process.env.IDLE_BUBBLES ?? 60) }, (_, i) => `Message ${i}: a line of text long enough to wrap in its bubble at this width`);

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  w-full
  h-full
  bg-white
`;

const Side = tiwi.view`
  flex
  flex-col
  w-60
  p-3
  bg-surface-2
`;

const Content = tiwi.view`
  relative
  flex
  flex-col
  grow
  min-w-0
`;

const Card = tiwi(Content)`
  m-2
  rounded-window-card
  corner-continuous
  overflow-hidden
`;

const SeeThroughCard = tiwi(Card)`
  opacity-[0.99]
`;

const Thread = tiwi.view`
  flex
  flex-col
  grow
  min-h-0
  gap-2
  p-3
  overflow-hidden
`;

const Bubble = tiwi.text`
  self-start
  max-w-80
  px-3
  py-1.5
  rounded-xl
  bg-surface-1
  text-sm
`;

const BlurHeader = tiwi.view`
  absolute
  top-0
  inset-x-0
  h-12
  bg-frosted-1
  backdrop-blur-[12px]
`;

const PlainHeader = tiwi.view`
  absolute
  top-0
  inset-x-0
  h-12
  bg-frosted-1
`;

const Compose = tiwi.view`
  shrink-0
  px-3
  py-2.5
  border-t
  border-line-0
`;

//
// Component.
//

const App: FC = () => {
  const Column = CARD === "2" ? SeeThroughCard : CARD === "1" ? Card : Content;
  return (
    <Page>
      <Side>
        <TextInput label="Far" shouldAutoFocus={FOCUS === "far"} testID="idle-far" />
      </Side>
      <Column>
        <Thread>
          {BUBBLES.map((b) => <Bubble key={b}>{b}</Bubble>)}
        </Thread>
        {HAS_BLUR ? <BlurHeader testID="idle-header" /> : <PlainHeader testID="idle-header" />}
        <Compose>
          {IS_AREA ? (
            <TextArea isGrowing label="Near" shouldAutoFocus={FOCUS === "near"} testID="idle-near" />
          ) : (
            <TextInput label="Near" shouldAutoFocus={FOCUS === "near"} testID="idle-near" />
          )}
        </Compose>
      </Column>
    </Page>
  );
};

render(<App />);

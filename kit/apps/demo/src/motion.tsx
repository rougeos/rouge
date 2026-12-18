// The motion screen: springs, layout, enter and exit, shared elements, loops, backdrop blur, and
// what runs on the UI thread (scroll-linked values and a drag).
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button";
import { Card } from "./card";
import { Column } from "./column";
import { Row } from "./row";


//
// Constants.
//

const TONES = ["rose", "amber", "emerald", "sky", "violet"] as const;

/** Blocks the JavaScript thread: animation must keep running (it lives in Rust). */
function blockJs(ms: number) {
  const end = Date.now() + ms;
  while (Date.now() < end) { /* busy */ }
}

//
// Style.
//

const Screen = tiwi(Row)`
  gap-4
  grow
  min-h-0
`;

const Stack = tiwi(Column)`
  gap-4
`;

const Line = tiwi(Row)`
  items-center
  gap-3
`;

const Pill = tiwi.view`
  h-9
  rounded-full
  bg-accent
  spring-bouncy

  ${{
    width: {
      narrow: "w-24",
      wide: "w-64",
    },
  }}
`;

const Chips = tiwi(Row)`
  gap-2
`;

const Chip = tiwi(Row)`
  items-center
  justify-center
  size-11
  rounded-xl

  ${{
    tone: {
      rose: "bg-rose-400",
      amber: "bg-amber-400",
      emerald: "bg-emerald-400",
      sky: "bg-sky-400",
      violet: "bg-violet-400",
    },
  }}
`;

const ChipLabel = tiwi.text`
  text-lg
  font-semibold
  text-white
`;

const Buttons = tiwi(Row)`
  gap-2
`;

const Toasts = tiwi(Column)`
  gap-1.5
  w-72
`;

const Toast = tiwi.view`
  px-3
  py-2
  rounded-lg
  bg-raised
  enter-scale
  exit-slide-down
`;

const Body = tiwi.text`
  text-sm
  text-ink
`;

const Stage = tiwi.view`
  w-64
  h-24
  rounded-2xl
  overflow-hidden
`;

const Page = tiwi(Column)`
  w-64
  h-24
  p-3
  rounded-2xl
  enter-push
  exit-push

  ${{
    page: {
      a: "bg-raised",
      b: "bg-accent-soft",
    },
  }}
`;

const PageTitle = tiwi.text`
  text-base
  font-semibold
  text-ink
`;

const PageHint = tiwi.text`
  text-xs
  text-muted
`;

const TopLine = tiwi(Row)`
  items-start
  gap-3
`;

const Hero = tiwi.view`
  bg-linear-to-br
  from-sky-400
  to-violet-500

  ${{
    size: {
      big: `
        w-64
        h-32
        rounded-3xl
      `,
      small: `
        size-12
        rounded-xl
      `,
    },
  }}
`;

const LoopLine = tiwi(Row)`
  items-center
  gap-4
`;

const Spinner = tiwi.view`
  size-10
  rounded-lg
  bg-linear-to-r
  from-accent
  to-teal-400
  animate-spin
`;

const Backdrop = tiwi.view`
  w-[420px]
  h-40
  rounded-2xl
  overflow-hidden
  bg-surface
`;

const Blob = tiwi.view`
  absolute
  size-28
  rounded-full
  loop-drift

  ${{
    at: {
      a: `
        left-2
        top-4
        bg-rose-400
      `,
      b: `
        left-40
        top-8
        bg-sky-400
      `,
      c: `
        left-72
        top-2
        bg-amber-300
      `,
    },
  }}
`;

const Glass = tiwi(Row)`
  absolute
  left-14
  top-12
  items-center
  justify-center
  w-72
  h-16
  rounded-2xl
  backdrop-blur-lg
  bg-white/20
  border
  border-white/40
`;

const GlassLabel = tiwi.text`
  text-base
  font-semibold
  text-white
`;

const Feed = tiwi(Column)`
  w-56
  h-56
  rounded-xl
  overflow-hidden
  bg-canvas
`;

const FeedHeader = tiwi(Row)`
  items-center
  px-3
  h-12
  bg-accent
`;

const OnAccent = tiwi.text`
  text-sm
  font-semibold
  text-white
`;

const FeedList = tiwi.scroll`
  grow
  min-h-0
`;

const FeedLine = tiwi.text`
  text-sm
  text-ink
  px-3
  py-1.5
`;

const DragColumn = tiwi(Column)`
  gap-3
  items-center
  w-48
`;

const DragCard = tiwi(Row)`
  items-center
  justify-center
  w-36
  h-24
  rounded-2xl
  bg-linear-to-br
  from-rose-400
  to-amber-300
  shadow-lg
`;

const Hint = tiwi.text`
  text-xs
  text-muted
`;

const Pair = tiwi(Row)`
  gap-4
`;

//
// Component.
//

export const Motion: FC = () => {
  const [wide, setWide] = useState(false);
  const [order, setOrder] = useState([1, 2, 3, 4, 5]);
  const [toasts, setToasts] = useState<number[]>([]);
  const [second, setSecond] = useState(false);
  const [expanded, setExpanded] = useState(false);
  return (
    <Screen>
      <Stack>
        <Card title="SPRING AND LAYOUT">
          <Line>
            <Button testID="toggle-spring" label="Spring" onPress={() => setWide((w) => !w)} />
            <Pill testID="pill" $width={wide ? "wide" : "narrow"} />
          </Line>
          <Line>
            <Button testID="shuffle" label="Shuffle" onPress={() => setOrder((o) => [...o.slice(2), ...o.slice(0, 2)])} />
            <Chips>
              {order.map((n) => (
                <Chip key={n} testID={`chip-${n}`} layout $tone={TONES[n - 1]}>
                  <ChipLabel>{String(n)}</ChipLabel>
                </Chip>
              ))}
            </Chips>
          </Line>
        </Card>
        <Card title="ENTER AND EXIT">
          <Buttons>
            <Button testID="toast-add" label="Add" onPress={() => setToasts((t) => [...t, Date.now()])} />
            <Button testID="toast-remove" label="Remove" onPress={() => setToasts((t) => t.slice(1))} />
          </Buttons>
          <Toasts>
            {toasts.map((t) => (
              <Toast key={t} layout>
                <Body>{`Toast ${new Date(t).toISOString().slice(17, 22)}`}</Body>
              </Toast>
            ))}
          </Toasts>
        </Card>
        <Card title="SCREENS AND SHARED ELEMENT">
          <Line>
            <Button testID="next" label={second ? "Back" : "Next"} onPress={() => setSecond((s) => !s)} />
            <Stage>
              {second ? (
                <Page key="b" testID="screen-b" $page="b">
                  <PageTitle>Screen B</PageTitle>
                  <PageHint>Back returns to A</PageHint>
                </Page>
              ) : (
                <Page key="a" testID="screen-a" $page="a">
                  <PageTitle>Screen A</PageTitle>
                  <PageHint>Press Next to push screen B</PageHint>
                </Page>
              )}
            </Stage>
          </Line>
          <TopLine>
            <Button testID="expand" label={expanded ? "Collapse" : "Expand"} onPress={() => setExpanded((e) => !e)} />
            {expanded ? (
              <Hero key="big" matched="hero" testID="hero-big" $size="big" />
            ) : (
              <Hero key="small" matched="hero" testID="hero-small" $size="small" />
            )}
          </TopLine>
        </Card>
      </Stack>
      <Stack>
        <Card title="LOOPS AND BACKDROP BLUR">
          <LoopLine>
            <Spinner testID="spinner" />
            <Button testID="block-js" label="Block JS 2 s" onPress={() => blockJs(2000)} />
          </LoopLine>
          <Backdrop>
            <Blob $at="a" />
            <Blob $at="b" />
            <Blob $at="c" />
            <Glass testID="glass">
              <GlassLabel>Backdrop blur</GlassLabel>
            </Glass>
          </Backdrop>
        </Card>
        <Card title="ON THE UI THREAD (Q74): SCROLL-LINKED AND DRAG">
          <Pair>
            <Feed>
              {/* Header fades and shrinks as the list scrolls: evaluated in Rust each frame. */}
              <FeedHeader testID="feed-header"
                bind={[{ p: "opacity", src: "feed", i: [0, 120], o: [1, 0.25] }, { p: "scale", src: "feed", i: [0, 120], o: [1, 0.9] }]}>
                <OnAccent>Scroll me</OnAccent>
              </FeedHeader>
              <FeedList testID="feed" scrollValue="feed">
                {Array.from({ length: 30 }, (_, i) => (
                  <FeedLine key={i}>{`Feed line ${i + 1}`}</FeedLine>
                ))}
              </FeedList>
            </Feed>
            <DragColumn>
              {/* Drag sideways: follows the pointer in Rust, springs back on release. */}
              <DragCard testID="drag-card" drag={{ axis: "x", value: "card", spring: [0.55, 0.4] }}>
                <OnAccent>Drag me</OnAccent>
              </DragCard>
              <Hint testID="drag-label" bind={[{ p: "opacity", src: "card", i: [-120, 0], o: [1, 0.2] }]}>
                Left: revealed
              </Hint>
            </DragColumn>
          </Pair>
        </Card>
      </Stack>
    </Screen>
  );
};

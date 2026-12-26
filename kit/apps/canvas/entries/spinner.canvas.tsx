// T1609's design round: today's two spinners and four designs, each in the places a spinner is
// used. The pictures of a snapshot hold every mark at one moment; a canvas window moves them.
import { useEffect, useState, type FC, type ReactNode } from "react";
import { entry, isSnapshot } from "@rouge-kit/canvas";
import { Button, Column, Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { CYCLES, STILL, SpinnerMark, type Design, type Tone } from "./spinnerMark.tsx";

//
// Types.
//

interface Candidate {
  readonly design: Design;
  readonly name: string;
  readonly note: string;
  /** The stuck window's disc has colors of its own. */
  readonly hasOwnColors?: boolean;
}

//
// Constants.
//

const CANDIDATES: readonly Candidate[] = [
  { design: "loader", name: "Today, apps", note: "1 turn a second" },
  { design: "stuck", name: "Today, stuck window", note: "0.96 s", hasOwnColors: true },
  { design: "comet", name: "A · Comet", note: "a soft tail, 0.9 s" },
  { design: "breath", name: "B · Breath", note: "grows and shrinks, 1.8 s" },
  { design: "dots", name: "C · Dots", note: "8 dots, 1.2 s" },
  { design: "ring", name: "D · Ring", note: "the pointer's, no disc" },
];

const DURATIONS = [200, 2000];

const SIZES = [12, 16, 20, 32];

//
// Props.
//

interface LineProps {
  readonly title: string;
  readonly render: (candidate: Candidate, at: number | undefined) => ReactNode;
}

interface PairProps {
  readonly candidate: Candidate;
  readonly children: (tone: Tone) => ReactNode;
}

interface PanelsProps {
  readonly candidate: Candidate;
  readonly side: number;
  readonly at: number | undefined;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
  p-2
`;

const Sheet = tiwi(Row)`
  items-center
  gap-2
`;

const Title = tiwi.text`
  w-32
  text-xs
  text-secondary
`;

const Cell = tiwi(Column)`
  w-36
  items-center
  gap-2
`;

const Tones = tiwi(Column)`
  items-center
  gap-2
`;

const Caption = tiwi(Row)`
  items-center
  gap-1
`;

const Moment = tiwi(Column)`
  w-12
  items-center
  gap-1
`;

const Name = tiwi.text`
  text-xs
  font-semibold
  text-primary
`;

const Note = tiwi.text`
  text-xs
  text-secondary
`;

const Pair = tiwi(Row)`
  items-center
  justify-center
  gap-3
`;

const FakeButton = tiwi(Row)`
  items-center
  h-7
  px-2
  gap-1.5
  rounded-lg
  corner-continuous
  bg-fill-2
`;

const Label = tiwi.text`
  text-xs
  text-primary
`;

const Panel = tiwi(Column)`
  w-16
  h-24
  items-center
  justify-center
  rounded-lg
  border
  border-line-1
  bg-window-content
`;

const TableRow = tiwi(Row)`
  w-full
  items-center
  h-7
  px-2
  gap-2
  border-b-hairline
  border-line-1
`;

const TableName = tiwi.text`
  grow
  text-xs
  text-primary
`;

const MenuBar = tiwi(Row)`
  w-full
  h-7
  items-center
  justify-center
  gap-3
  bg-black
`;

const Clock = tiwi.text`
  text-xs
  text-white
`;

const Picture = tiwi.view`
  w-full
  h-28
  rounded-lg
  border
  border-line-1
  bg-window-content
  overflow-hidden
`;

const PictureBar = tiwi(Row)`
  h-6
  px-2
  gap-1
  items-center
  bg-fill-2
`;

const PictureDot = tiwi.view`
  w-2
  h-2
  rounded-full
  bg-fill-4
`;

const PictureText = tiwi.view`
  mx-2
  mt-2
  h-2
  rounded-full
  bg-fill-4

  ${{
    length: {
      short: `w-20`,
      medium: `w-24`,
      long: `w-28`,
    },
  }}
`;

const Dim = tiwi(Row)`
  absolute
  left-0
  top-0
  w-full
  h-full
  items-center
  justify-center
  gap-3
  bg-black/45
`;

const PointerEdge = tiwi(Row)`
  w-7
  h-7
  items-center
  justify-center
  rounded-full
  bg-white
`;

const PointerDisc = tiwi(Row)`
  w-6
  h-6
  items-center
  justify-center
  rounded-full
  bg-black
`;

const Backdrop = tiwi.view`
  w-full
  h-16
  rounded-lg
  overflow-hidden
  bg-window-content
`;

const Blob = tiwi.view`
  absolute
  w-14
  h-14
  rounded-full

  ${{
    hue: {
      warm: `
        bg-red-500
        -top-2
        left-2
      `,
      cool: `
        bg-blue-500
        top-4
        right-2
      `,
    },
  }}
`;

const Glass = tiwi(Row)`
  absolute
  left-3
  right-3
  top-2
  bottom-2
  items-center
  justify-center
  gap-3
  rounded-lg
  bg-material
  backdrop-material
`;

const Late = tiwi.view`
  enter-fade
  enter-delay-300
`;

const Slot = tiwi(Row)`
  h-6
  items-center
  justify-center
`;

//
// Component.
//

const TonePair: FC<PairProps> = props => {
  const { candidate, children } = props;

  return (
    <Pair>
      {children("ink")}
      {candidate.hasOwnColors ? undefined : children("accent")}
    </Pair>
  );
};

const Line: FC<LineProps> = props => {
  const { title, render } = props;

  return (
    <Sheet>
      <Title>{title}</Title>
      {CANDIDATES.map(candidate => (
        <Cell key={candidate.design}>{render(candidate, isSnapshot() ? STILL * CYCLES[candidate.design] : undefined)}</Cell>
      ))}
    </Sheet>
  );
};

const Panels: FC<PanelsProps> = props => {
  const { candidate, side, at } = props;

  return (
    <TonePair candidate={candidate}>
      {tone => (
        <Panel key={tone}>
          <SpinnerMark design={candidate.design} side={side} tone={tone} at={at} />
        </Panel>
      )}
    </TonePair>
  );
};

const Compare: FC = () => {
  const [load, setLoad] = useState<number>();

  useEffect(() => {
    if (load === undefined) {
      return;
    }
    const timer = setTimeout(() => setLoad(undefined), load);
    return () => clearTimeout(timer);
  }, [load]);

  return (
    <Page>
      <Line title="" render={candidate => [<Name key="name">{candidate.name}</Name>, <Note key="note">{candidate.note}</Note>]} />
      <Line
        title="In a button, 16"
        render={(candidate, at) => (
          <TonePair candidate={candidate}>
            {tone => (
              <FakeButton key={tone}>
                <SpinnerMark design={candidate.design} side={16} tone={tone} at={at} />
                <Label>Save</Label>
              </FakeButton>
            )}
          </TonePair>
        )}
      />
      <Line title="Empty panel, 32" render={(candidate, at) => <Panels candidate={candidate} side={32} at={at} />} />
      <Line
        title="Alone: 12, 16, 20, 32"
        render={(candidate, at) => (
          <Tones>
            {(candidate.hasOwnColors ? ["ink" as const] : ["ink" as const, "accent" as const]).map(tone => (
              <Pair key={tone}>
                {SIZES.map(side => <SpinnerMark key={side} design={candidate.design} side={side} tone={tone} at={at} />)}
              </Pair>
            ))}
          </Tones>
        )}
      />
      <Line
        title="Beside text, 12"
        render={(candidate, at) => (
          <TonePair candidate={candidate}>
            {tone => (
              <Caption key={tone}>
                <SpinnerMark design={candidate.design} side={12} tone={tone} at={at} />
                <Note>Syncing</Note>
              </Caption>
            )}
          </TonePair>
        )}
      />
      <Line
        title="Table row, 16"
        render={(candidate, at) => [
          <TableRow key="one">
            <TableName>Report.pdf</TableName>
            <SpinnerMark design={candidate.design} side={16} tone="ink" at={at} />
          </TableRow>,
          <TableRow key="two">
            <TableName>Photos</TableName>
            <SpinnerMark design={candidate.design} side={16} tone="accent" at={at} />
          </TableRow>,
        ]}
      />
      <Line
        title="Menu bar, 16"
        render={(candidate, at) => (
          <MenuBar>
            <SpinnerMark design={candidate.design} side={16} tone="white" at={at} />
            <SpinnerMark design={candidate.design} side={16} tone="accent" at={at} />
            <Clock>9:30</Clock>
          </MenuBar>
        )}
      />
      <Line
        title="Stuck window, 32"
        render={(candidate, at) => (
          <Picture>
            <PictureBar>
              <PictureDot />
              <PictureDot />
              <PictureDot />
            </PictureBar>
            <PictureText $length="medium" />
            <PictureText $length="short" />
            <PictureText $length="long" />
            <Dim>
              <SpinnerMark design={candidate.design} side={32} tone="white" at={at} />
              {candidate.hasOwnColors ? undefined : <SpinnerMark design={candidate.design} side={32} tone="accent" at={at} />}
            </Dim>
          </Picture>
        )}
      />
      <Line
        title="Pointer's disc"
        render={(candidate, at) =>
          candidate.hasOwnColors ? (
            <SpinnerMark design={candidate.design} side={32} tone="accent" at={at} />
          ) : (
            <PointerEdge>
              <PointerDisc>
                <SpinnerMark design={candidate.design} side={16} tone="accent" at={at} />
              </PointerDisc>
            </PointerEdge>
          )
        }
      />
      <Line
        title="On material, 20"
        render={(candidate, at) => (
          <Backdrop>
            <Blob $hue="warm" />
            <Blob $hue="cool" />
            <Glass>
              <SpinnerMark design={candidate.design} side={20} tone="ink" at={at} />
              {candidate.hasOwnColors ? undefined : <SpinnerMark design={candidate.design} side={20} tone="accent" at={at} />}
            </Glass>
          </Backdrop>
        )}
      />
      <Line
        title="Reduced motion, fades"
        render={candidate => (
          <TonePair candidate={candidate}>
            {tone => <SpinnerMark key={tone} design={candidate.design} side={20} tone={tone} at={undefined} isResting />}
          </TonePair>
        )}
      />
      <Line
        title="Shows after 0.3 s"
        render={(candidate, at) => (
          <Slot>
            {load === undefined ? undefined : (
              <Late>
                <SpinnerMark design={candidate.design} side={20} tone="ink" at={at} />
              </Late>
            )}
          </Slot>
        )}
      />
      <Sheet>
        <Title>{load === undefined ? "Press one:" : "Loading"}</Title>
        {DURATIONS.map(duration => (
          <Button key={duration} isDisabled={load !== undefined} onPress={() => setLoad(duration)}>
            {duration < 1000 ? `Load for ${duration} ms` : `Load for ${duration / 1000} s`}
          </Button>
        ))}
      </Sheet>
    </Page>
  );
};

const Strip: FC = () => (
  <Page>
    {CANDIDATES.map(candidate => (
      <Sheet key={candidate.design}>
        <Title>{candidate.name}</Title>
        {Array.from({ length: 10 }, (_, i) => (
          <Moment key={i}>
            <SpinnerMark design={candidate.design} side={32} tone="ink" at={(CYCLES[candidate.design] * i) / 10} />
            <SpinnerMark design={candidate.design} side={16} tone="accent" at={(CYCLES[candidate.design] * i) / 10} />
            <Note>{Math.round(CYCLES[candidate.design] * i * 100)} ms</Note>
          </Moment>
        ))}
      </Sheet>
    ))}
  </Page>
);

export const SpinnerDesigns = entry("Spinner: designs (compare)", () => <Compare />, {
  group: "Components/Spinner",
  size: "content",
  moving: true,
});

export const SpinnerStrip = entry("Spinner: one turn, ten moments", () => <Strip />, {
  group: "Components/Spinner",
  size: "content",
  hidden: true,
});

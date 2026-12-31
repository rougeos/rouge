// Made-up content for the windows of the docking round (T2905). Each lays itself out to its width,
// so that a picture cut or drawn anew can be told apart.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";

//
// Types.
//

export type Kind = "note" | "files" | "log";

//
// Constants.
//

type Tone = "full" | "strong" | "half" | "faint" | "gray" | "pale";

const FILES: readonly { readonly name: Text; readonly tone: Tone }[] = [
  { name: t`Harbour`, tone: "full" }, { name: t`Lighthouse`, tone: "gray" }, { name: t`Ferry`, tone: "half" },
  { name: t`Market`, tone: "pale" }, { name: t`Old Town`, tone: "faint" }, { name: t`Cliffs`, tone: "gray" },
  { name: t`Ticket`, tone: "pale" }, { name: t`Map`, tone: "strong" }, { name: t`Dinner`, tone: "half" },
];
const LINES: readonly Text[] = [
  t`09:12  checking out the sources`, t`09:12  42 files changed`, t`09:14  building for arm64`, t`09:19  building for x86_64`,
  t`09:31  running the checks`, t`09:40  312 checks passed, 0 failed`, t`09:41  pictures written to the folder`,
];

//
// Props.
//

interface HalvesContentProps {
  readonly kind: Kind;
}

//
// Style.
//

const Page = tiwi(Column)`
  size-full
  overflow-hidden
  gap-3
  p-5
`;

const Heading = tiwi.text`
  text-lg
  font-semibold
  text-primary
`;

const Body = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
`;

const Grid = tiwi(Row)`
  flex-wrap
  gap-4
`;

const Item = tiwi(Column)`
  items-center
  gap-1
  w-24
`;

const Thumb = tiwi.view`
  w-24
  h-16
  rounded-lg

  ${{
    tone: {
      full: "bg-accent",
      strong: "bg-accent/80",
      half: "bg-accent/55",
      faint: "bg-accent/30",
      gray: "bg-fill-1",
      pale: "bg-fill-2",
    },
  }}
`;

const Name = tiwi.text`
  text-xs
  text-primary
`;

const Line = tiwi.text`
  text-xs
  font-mono
  text-secondary
  truncate
`;

//
// Component.
//

export const HalvesContent: FC<HalvesContentProps> = props => {
  const { kind } = props;
  if (kind === "note") {
    return (
      <Page>
        <Heading><Tr>Four days on the coast</Tr></Heading>
        <Body><Tr>Arrive on the morning train and leave the bags at the guesthouse by the harbour. The ferry runs every forty minutes, so there is no need to plan the crossing.</Tr></Body>
        <Body><Tr>Second day: walk the cliff path to the lighthouse and come back by bus. Lunch at the market if it is not raining, and the small museum if it is.</Tr></Body>
        <Body><Tr>Still to do: book dinner for Friday, ask about bicycles, and check when the last boat goes back.</Tr></Body>
      </Page>
    );
  }
  if (kind === "files") {
    return (
      <Page>
        <Grid>
          {FILES.map((f, i) => (
            <Item key={i}>
              <Thumb $tone={f.tone} />
              <Name>{f.name}</Name>
            </Item>
          ))}
        </Grid>
      </Page>
    );
  }
  return (
    <Page>
      {LINES.map((line, i) => <Line key={i}>{line}</Line>)}
    </Page>
  );
};

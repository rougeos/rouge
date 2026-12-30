// The look that Storage's bar and Battery's share (T372; owner, 2026-12-30: "The battery bar should
// look more like the storage bar."): a headline, a line under it, one rounded bar split into its
// parts, and under the bar what each color is, with how much. The colors are this picture's own
// (fixed, as a chart's are), not tokens; what is not used is the panel's fill.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";

//
// Types.
//

export type SplitTone = "files" | "apps" | "rest" | "free" | "battery" | "charging" | "low";

export interface SplitPart {
  readonly tone: SplitTone;
  /** In the key under the bar: the part's name and how much. */
  readonly label: string;
  /** Its share of the bar, from 0 to 1. */
  readonly share: number;
}

//
// Props.
//

interface SplitBarProps {
  readonly headline: string;
  /** At the end of the headline's line. */
  readonly aside: string | undefined;
  readonly note: string | undefined;
  /** A second headline over the bar, where the bar is of something else than the first says. */
  readonly over: string | undefined;
  readonly parts: readonly SplitPart[];
  readonly testID: string;
  /** Under the key. */
  readonly children?: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-2
  w-full
  py-3
`;

const Head = tiwi(Row)`
  items-center
  justify-between
  gap-2
`;

const Headline = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const NoteText = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

const Bar = tiwi(Row)`
  h-3
  w-full
  rounded-full
  overflow-hidden
`;

const Part = tiwi.view`
  h-full

  ${{
    tone: {
      files: "bg-[#3d8ef7]",
      apps: "bg-[#6f6cf0]",
      rest: "bg-[#8b8d98]",
      free: "bg-fill-3",
      battery: "bg-[#30B158]",
      charging: "bg-[#9EDDB2]",
      low: "bg-[#E39A01]",
    },
  }}
`;

const Key = tiwi(Row)`
  gap-4
  flex-wrap
`;

const KeyItem = tiwi(Row)`
  items-center
  gap-1.5
`;

const Dot = tiwi.view`
  size-2
  rounded-full

  ${{
    tone: {
      files: "bg-[#3d8ef7]",
      apps: "bg-[#6f6cf0]",
      rest: "bg-[#8b8d98]",
      free: "bg-fill-3",
      battery: "bg-[#30B158]",
      charging: "bg-[#9EDDB2]",
      low: "bg-[#E39A01]",
    },
  }}
`;

//
// Component.
//

export const SplitBar: FC<SplitBarProps> = props => {
  const { headline, aside, note, over, parts, testID, children } = props;

  return (
    <Layout role="group" aria-label={headline} testID={testID}>
      <Head role="none">
        <Headline>{headline}</Headline>
        {aside != null ? <NoteText>{aside}</NoteText> : null}
      </Head>
      {note != null ? <NoteText>{note}</NoteText> : null}
      {over != null ? <Headline>{over}</Headline> : null}
      {parts.length > 0 ? (
        <>
          <Bar role="none">
            {parts.map((p) => <Part key={p.tone} role="none" $tone={p.tone} style={{ w: `${p.share * 100}%` }} />)}
          </Bar>
          <Key role="none">
            {parts.map((p) => (
              <KeyItem key={p.tone} role="none">
                <Dot role="none" $tone={p.tone} />
                <NoteText>{p.label}</NoteText>
              </KeyItem>
            ))}
          </Key>
        </>
      ) : null}
      {children}
    </Layout>
  );
};

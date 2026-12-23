// The frame of each page of the emoji trial (T131), a dev-only trial on its branch, not to land as
// it is: the switch between the emoji fonts given, the one in use, and what is drawn by what;
// without a font, the reason in words and nothing else, so that no emoji is drawn by the
// system's own font in its place.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, SegmentedControl, Text } from "@rouge-kit/components";
import { Tr, t } from "@rouge-kit/intl";
import { useEmojiFonts } from "./useEmojiFonts.ts";

//
// Props.
//

interface EmojiTrialProps {
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-[1800px]
  gap-6
`;

const Header = tiwi(Row)`
  items-center
  gap-4
`;

const Note = tiwi.text`
  w-[1100px]
  text-xs
  text-secondary
  whitespace-normal
`;

const Missing = tiwi.text`
  w-[900px]
  text-[15px]
  text-primary
  whitespace-normal
`;

//
// Component.
//

export const EmojiTrial: FC<EmojiTrialProps> = props => {
  const { children } = props;
  const { given, chosen, choose } = useEmojiFonts();
  const loaded = given?.fonts.filter((f) => f.isLoaded) ?? [];
  const refused = given?.fonts.filter((f) => !f.isLoaded) ?? [];
  const inUse = chosen ?? "";

  if (given === undefined) {
    return (
      <Layout>
        <Missing><Tr>No emoji font to compare: this native module predates the trial. Build the branch's module and open the entry again.</Tr></Missing>
      </Layout>
    );
  }

  if (loaded.length === 0) {
    return (
      <Layout>
        <Missing><Tr>No emoji font to compare: the canvas was started without one. Fetch the fonts into build/t131/fonts of this worktree (kit/apps/prototypes/dev/emoji-fonts.sh) and name them in KIT_DEV_EMOJI_FONTS (label=path pairs separated by colons), or in build/preview.env for the preview window. Until then nothing is drawn here, since the emoji would come from the system's own font.</Tr></Missing>
        {refused.map((f) => {
          const reason = f.reason ?? "";
          return <Missing key={f.label}><Tr>{f.label}: not loaded ({reason}).</Tr></Missing>;
        })}
      </Layout>
    );
  }

  return (
    <Layout>
      <Header>
        <SegmentedControl label={t`Emoji font`} options={loaded.map((f) => ({ value: f.label, label: f.label }))} value={chosen} testID="emoji-font" onChange={choose} />
        <Text $tone="secondary"><Tr>In use: {inUse}</Tr></Text>
      </Header>
      <Note><Tr>Every emoji here is drawn by our renderer from the font chosen above, a file given when the canvas started; Latin text is the interface font. Each line starts and ends with Latin letters (Aa, xy) to show the baseline and spacing beside them.</Tr></Note>
      {refused.map((f) => {
        const reason = f.reason ?? "";
        return <Note key={f.label}><Tr>{f.label}: not loaded ({reason}).</Tr></Note>;
      })}
      {children}
    </Layout>
  );
};

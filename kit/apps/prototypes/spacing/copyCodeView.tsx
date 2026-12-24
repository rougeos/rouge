// A code view for the spacing review (T454): a still copy of the library's (codeView.tsx) with a
// tag, a note and line numbers, its code in one ink.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr } from "@rouge-kit/intl";
import { Button, Column, Row } from "@rouge-kit/components";
import { copy } from "@rouge-kit/icons";
import { useMeasures } from "./measures.ts";
import { SpaceMark } from "./spaceMark.tsx";

//
// Constants.
//

const LINES = ["use kit_macros::tiwi;", "", "pub Card = view \"p-3 rounded-xl\";"];

const HEADER = 36;
const COPY = 20;
const LINE = 20;
const NOTE_LINE = 16;
const SIDE = 12;
/** The header's and the note's lines at their bottom. */
const RULE = 1;

//
// Style.
//

const Frame = tiwi(Column)`
  relative
  w-[520px]
  rounded-xl
  corner-continuous
  bg-surface-3
  border-hairline
  border-line-1
`;

const Header = tiwi(Row)`
  items-center
  gap-2
  h-9
  ps-3
  border-b
  border-line-0
`;

const Title = tiwi.text`
  text-xs
  font-medium
  text-primary-solid
`;

const Tag = tiwi(Row)`
  relative
  items-center
  rounded-md
  corner-continuous
  bg-fill-3
`;

const TagText = tiwi.text`
  text-[11px]
  leading-[14px]
  font-medium
  text-primary-solid
`;

const Spacer = tiwi.view`
  grow
`;

const Held = tiwi(Row)`
  relative
`;

const NoteBand = tiwi(Row)`
  relative
  px-3
  border-b
  border-line-0
`;

const Note = tiwi.text`
  text-xs
  text-secondary-solid
`;

const Body = tiwi(Column)`
  relative
  p-3
`;

const CodeLine = tiwi(Row)`
  relative
  h-5
`;

const LineNumber = tiwi.text`
  w-2
  text-end
  font-mono
  text-code-sm
  text-tertiary-solid
  tabular-nums
`;

const Code = tiwi.text`
  font-mono
  text-code-sm
  text-syntax-plain
`;

//
// Component.
//

export const CopyCodeView: FC = () => {
  const s = useMeasures();
  const NUMBER = 8;
  return (
    <Frame role="none">
      <Header style={{ pr: s.codeHeaderEnd }}>
        <Title><Tr>Rust</Tr></Title>
        <Tag style={{ h: s.codeTagHeight, pl: s.codeTag, pr: s.codeTag }}>
          <TagText><Tr>Proposed</Tr></TagText>
          <SpaceMark value={s.codeTag} change="codeTag" left={0} top={0} width={s.codeTag} height={s.codeTagHeight} number="above" />
          <SpaceMark value={s.codeTag} change="codeTag" right={0} top={0} width={s.codeTag} height={s.codeTagHeight} number="above" />
        </Tag>
        <Spacer />
        <Held>
          <Button variant="light" isBare size="small" icon={copy}>Copy</Button>
          <SpaceMark value={s.codeHeaderEnd} change="codeHeaderEnd" right={-s.codeHeaderEnd} top={0} width={s.codeHeaderEnd} height={COPY} number="above" />
        </Held>
      </Header>
      <NoteBand style={{ h: NOTE_LINE + 2 * s.codeNote + RULE, pt: s.codeNote }}>
        <Note><Tr>This interface is a proposal and is not built yet.</Tr></Note>
        <SpaceMark value={s.codeNote} change="codeNote" left={0} top={0} right={0} height={s.codeNote} number="end" />
        <SpaceMark value={s.codeNote} change="codeNote" left={0} bottom={0} right={0} height={s.codeNote} number="end" />
      </NoteBand>
      <Body>
        {LINES.map((line, i) => (
          <CodeLine key={i}>
            <LineNumber>{String(i + 1)}</LineNumber>
            <Code style={{ ml: s.codeNumberGap }}>{line}</Code>
            {i === LINES.length - 1 ? (
              <>
                <SpaceMark value={SIDE} left={-SIDE} top={0} width={SIDE} height={LINE} number="below" />
                <SpaceMark value={s.codeNumberGap} change="codeNumberGap" left={NUMBER} top={0} width={s.codeNumberGap} height={LINE} number="below" />
              </>
            ) : undefined}
          </CodeLine>
        ))}
        <SpaceMark value={SIDE} left={0} top={0} right={0} height={SIDE} number="end" />
        <SpaceMark value={SIDE} left={0} bottom={0} right={0} height={SIDE} number="end" />
      </Body>
      <SpaceMark value={(HEADER - COPY) / 2} left={0} top={0} right={0} height={(HEADER - COPY) / 2} number="end" />
    </Frame>
  );
};

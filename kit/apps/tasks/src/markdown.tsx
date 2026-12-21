// A task's body drawn from its Markdown blocks (markdown.ts): headings, paragraphs, lists and
// checklists (drawn, not clickable), code blocks and inline code in the monospace font, bold and
// italic. A paragraph is one text that wraps; a paragraph that mixes styles holds its runs as
// texts inside it (kit/docs/proposals/inline-text.md). It was a row of words, a text each, which
// made a long log thousands of elements and every key typed in the window cost a frame (T293).
import { tiwi } from "@rouge-kit/style";
import { check } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";
import { useMemo, type FC } from "react";
import { parseMarkdown, withLogTimes, type Block, type Run } from "./markdown.ts";
import { strings } from "./strings.ts";

//
// Constants.
//

const LEVEL = ["one", "one", "two", "three", "three", "three", "three"] as const;

//
// Props.
//

interface InlineProps {
  readonly runs: readonly Run[];
  /** The text a paragraph in one style is drawn as. */
  readonly as?: typeof P;
}

interface BlockViewProps {
  readonly b: Block;
  readonly id?: string;
}

interface MarkdownProps {
  readonly source: string;
  readonly testID?: string;
  /** Writes the time of each line of the Log section in place of its stamp. */
  readonly logTime?: (seconds: number) => string;
}

//
// Style.
//

const Blocks = tiwi.view`
  flex
  flex-col
  w-full
  gap-2
`;

const H = tiwi.text`
  w-full
  whitespace-normal
  font-semibold
  text-primary

  ${{
    level: {
      one: `
        text-base
        pt-2
      `,
      two: `
        text-sm
        pt-2
      `,
      three: `
        text-xs
        pt-1
      `,
    },
  }}
`;

const P = tiwi.text`
  w-full
  whitespace-normal
  text-xs
  text-primary
`;

// A run of a paragraph in its own style, inside the paragraph's text. A run takes the
// paragraph's line, so inline code sets text-code-xs's size alone, not its line height.
const RunText = tiwi.text`
  ${{
    bold: "font-semibold",
    italic: "italic",
    code: `
      font-mono
      text-[12px]
    `,
    muted: "text-secondary",
  }}
`;

const Item = tiwi.view`
  flex
  flex-row
  items-start
  w-full
  gap-2

  ${{
    depth: {
      "0": "",
      "1": "ps-5",
      "2": "ps-10",
      "3": "ps-15",
      "4": "ps-20",
    },
  }}
`;

const Marker = tiwi.text`
  shrink-0
  text-xs
  text-secondary
  min-w-3
  text-end
`;

const ItemBody = tiwi.view`
  flex
  flex-col
  grow
  w-0
  min-w-0
`;

const Box = tiwi.view`
  shrink-0
  size-3.5
  mt-0.5
  rounded-sm
  corner-continuous
  items-center
  justify-center

  ${{
    on: {
      yes: `
        bg-accent
        text-on-accent
      `,
      no: `
        border
        border-line-3
      `,
    },
  }}
`;

const Code = tiwi.view`
  w-full
  px-3
  py-2
  rounded-md
  corner-continuous
  bg-fill-1
`;

const CodeText = tiwi.text`
  w-full
  whitespace-normal
  font-mono
  text-code-xs
  text-primary
`;

const Rule = tiwi.view`
  w-full
  h-px
  bg-line-1
  my-1
`;

const Paragraph = tiwi.view`
  w-full
`;

//
// Component.
//

const Inline: FC<InlineProps> = props => {
  const { runs, as: Text = P } = props;
  const isPlain = runs.length <= 1 && !runs[0]?.bold && !runs[0]?.italic && !runs[0]?.code && !runs[0]?.muted;
  if (isPlain) return <Text>{runs[0]?.text ?? ""}</Text>;
  return (
    <Text>
      {runs.map((r, i) => (
        <RunText key={i} $bold={!!r.bold} $italic={!!r.italic} $code={!!r.code} $muted={!!r.muted}>{r.text}</RunText>
      ))}
    </Text>
  );
};


const BlockView: FC<BlockViewProps> = props => {
  const { b, id } = props;
  switch (b.kind) {
    case "heading":
      return <H testID={id} role="heading" $level={LEVEL[b.level]!}>{b.runs.map((r) => r.text).join("")}</H>;
    case "paragraph":
      return <Paragraph role="none" testID={id}><Inline runs={b.runs} /></Paragraph>;
    case "item":
      return (
        <Item testID={id} role="listitem" $depth={String(b.depth) as "0"} aria-label={b.checked == null ? undefined : `${b.checked ? strings.checked : strings.unchecked}: ${b.runs.map((r) => r.text).join("")}`}>
          {b.checked == null ? <Marker>{b.marker}</Marker> : (
            <Box role="none" $on={b.checked ? "yes" : "no"}>{b.checked ? <Icon icon={check} size={10} stroke={3} /> : null}</Box>
          )}
          <ItemBody role="none"><Inline runs={b.runs} /></ItemBody>
        </Item>
      );
    case "code":
      return <Code testID={id} role="none"><CodeText>{b.text}</CodeText></Code>;
    case "rule":
      return <Rule testID={id} role="none" />;
  }
};


/** `logTime`, when given, writes the time of each line of the Log section in place of its stamp. */
export const Markdown: FC<MarkdownProps> = props => {
  const { source, testID, logTime } = props;
  const blocks = useMemo(() => (logTime ? withLogTimes(parseMarkdown(source), logTime) : parseMarkdown(source)), [source, logTime]);
  return (
    <Blocks role="none" testID={testID}>
      {blocks.map((b, i) => <BlockView key={i} b={b} id={testID && `${testID}-${i}`} />)}
    </Blocks>
  );
};

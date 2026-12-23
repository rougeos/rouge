// A task's body, or a coordinator's report, drawn from its Markdown blocks (markdown.ts):
// headings, paragraphs, lists and checklists (drawn, not clickable), code blocks and inline code in
// the monospace font, bold and italic, and in a report the ids of tasks as links that open them. A paragraph is one text that wraps; a paragraph that mixes styles holds its runs as
// texts inside it (kit/docs/proposals/inline-text.md). It was a row of words, a text each, which
// made a long log thousands of elements and every key typed in the window cost a frame (T293).
import { tiwi } from "@rouge-kit/style";
import { check } from "@rouge-kit/icons";
import { Column, Icon, Link, Row } from "@rouge-kit/components";
import { useMemo, type FC } from "react";
import { parseMarkdown, withLogTimes, withTaskLinks, type Block, type Run } from "./markdown.ts";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

const LEVEL = ["one", "one", "two", "three", "three", "three", "three"] as const;

//
// Props.
//

/** Ids of tasks drawn as links that open the task. */
export interface TaskLinks {
  /** Whether the board has the task. */
  readonly isKnown: (tid: string) => boolean;
  readonly onOpen: (tid: string) => void;
}

interface InlineProps {
  readonly runs: readonly Run[];
  /** The text a paragraph in one style is drawn as. */
  readonly as?: typeof P;
  readonly id?: string;
  readonly onTask?: (tid: string) => void;
}

interface BlockViewProps {
  readonly b: Block;
  readonly id?: string;
  readonly onTask?: (tid: string) => void;
}

interface MarkdownProps {
  readonly source: string;
  readonly testID?: string;
  /** Writes the time of each line of the Log section in place of its stamp. */
  readonly logTime?: (seconds: number) => string;
  /** Draws each id of a task the board has as a link that opens it. */
  readonly taskLinks?: TaskLinks;
}

//
// Style.
//

const Blocks = tiwi(Column)`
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

const Item = tiwi(Row)`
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

const ItemBody = tiwi(Column)`
  grow
  w-0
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
  const { runs, as: Text = P, id, onTask } = props;
  const isPlain = runs.length <= 1 && !runs[0]?.bold && !runs[0]?.italic && !runs[0]?.code && !runs[0]?.muted && !runs[0]?.task;
  if (isPlain) return <Text>{runs[0]?.text ?? ""}</Text>;
  return (
    <Text>
      {runs.map((r, i) => (r.task && onTask ? (
        <Link key={i} testID={id && `${id}-${r.task}`} onPress={() => onTask(r.task!)}>{r.text}</Link>
      ) : (
        <RunText key={i} $bold={!!r.bold} $italic={!!r.italic} $code={!!r.code} $muted={!!r.muted}>{r.text}</RunText>
      )))}
    </Text>
  );
};


const BlockView: FC<BlockViewProps> = props => {
  const { b, id, onTask } = props;
  switch (b.kind) {
    case "heading":
      return <H testID={id} role="heading" $level={LEVEL[b.level]!}>{b.runs.map((r) => r.text).join("")}</H>;
    case "paragraph":
      return <Paragraph role="none" testID={id}><Inline runs={b.runs} id={id} onTask={onTask} /></Paragraph>;
    case "item": {
      const item = b.runs.map((r) => r.text).join("");
      return (
        <Item testID={id} role="listitem" $depth={String(b.depth) as "0"} aria-label={b.checked == null ? undefined : b.checked ? t`Done: ${item}` : t`Not done: ${item}`}>
          {b.checked == null ? <Marker>{b.marker}</Marker> : (
            <Box role="none" $on={b.checked ? "yes" : "no"}>{b.checked ? <Icon icon={check} size={10} stroke={3} /> : null}</Box>
          )}
          <ItemBody role="none"><Inline runs={b.runs} id={id} onTask={onTask} /></ItemBody>
        </Item>
      );
    }
    case "code":
      return <Code testID={id} role="none"><CodeText>{b.text}</CodeText></Code>;
    case "rule":
      return <Rule testID={id} role="none" />;
  }
};


/** `logTime`, when given, writes the time of each line of the Log section in place of its stamp;
 *  `taskLinks`, each id of a task the board has as a link that opens it. */
export const Markdown: FC<MarkdownProps> = props => {
  const { source, testID, logTime, taskLinks } = props;
  const blocks = useMemo(() => {
    const parsed = logTime ? withLogTimes(parseMarkdown(source), logTime) : parseMarkdown(source);
    return taskLinks ? withTaskLinks(parsed, taskLinks.isKnown) : parsed;
  }, [source, logTime, taskLinks?.isKnown]);
  return (
    <Blocks role="none" testID={testID}>
      {blocks.map((b, i) => <BlockView key={i} b={b} id={testID && `${testID}-${i}`} onTask={taskLinks?.onOpen} />)}
    </Blocks>
  );
};

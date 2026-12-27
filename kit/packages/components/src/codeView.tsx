// The code view: source text in the monospace font (Fira Code, without ligatures), colored by
// kind of token (syntax.ts; the `syntax-*` tokens in kit/design/tokens.md), on the code well
// (surface-3), in light and dark. A header names it, with an optional badge and note, and a Copy
// button when the caller can put text on the clipboard. Long lines scroll sideways; nothing wraps.
//
// What it does not do, and why: the text is not selectable. The framework's text can be made
// selectable one text element at a time (`select-text`), but a colored line is several text
// elements (the framework has no runs of differently colored text in one element), and a
// selection cannot cross elements; so the Copy button is the way to take the code. The clipboard
// is a platform service the framework does not have yet (design/inventory.md), so the caller
// supplies `onCopy`; without it there is no button.
import { check, copy } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { useEffect, useMemo, useRef, useState, type FC } from "react";
import { Button } from "./button.tsx";
import { drawnRuns, tokenize, type SyntaxLanguage, type TokenKind, type TokenLines } from "./syntax.ts";
import { Tr, type Text } from "@rouge-kit/intl";

//
// Constants.
//

/** How long the Copy button reads "Copied" (components.md, the copy pattern). */
export const COPIED_MS = 1500;

/** One run of a line, in its kind's ink: a run of the line's paragraph (inline text,
 *  docs/proposals/inline-text.md), which brings the font and the plain ink, so a plain run is
 *  bare text and a colored one sets only its color. Plain elements with whole class strings rather
 *  than styled components, and one paragraph a line rather than a row of texts: a page of code is
 *  a thousand runs or more, and each element and each paragraph is paid for on every visit (the
 *  canvas's switch check, T148, T190). */
function run(kind: TokenKind, text: string, key: number) {
  switch (kind) {
    case "keyword": return <text key={key} className="text-syntax-keyword">{text}</text>;
    case "string": return <text key={key} className="text-syntax-string">{text}</text>;
    case "number": return <text key={key} className="text-syntax-number">{text}</text>;
    case "comment": return <text key={key} className="text-syntax-comment">{text}</text>;
    case "type": return <text key={key} className="text-syntax-type">{text}</text>;
    case "function": return <text key={key} className="text-syntax-function">{text}</text>;
    case "tag": return <text key={key} className="text-syntax-tag">{text}</text>;
    case "attribute": return <text key={key} className="text-syntax-attribute">{text}</text>;
    case "punctuation": return <text key={key} className="text-syntax-punctuation">{text}</text>;
    default: return text;
  }
}

//
// Props.
//

export interface CodeViewProps {
  /** The source text. Tokenized once per text and language (kept), never while drawing. */
  readonly code: string;
  readonly language: SyntaxLanguage;
  /** The header's name for the code ("TSX", "Rust"); without it, and without `badge` and
   *  `onCopy`, there is no header. */
  readonly title?: Text;
  /** A short word in a capsule after the title ("Proposed"). */
  readonly badge?: string;
  /** One line under the header, in secondary ink. */
  readonly note?: string;
  /** Numbers in a column before the lines. Off by default. */
  readonly hasLineNumbers?: boolean;
  /** The accessible name; default: the title. */
  readonly label?: Text;
  readonly testID?: string;
  /** Puts the text on the clipboard; true (or a promise of true) once it is there. With it, the
   *  header shows a Copy button that reads "Copied" for 1.5 s after a copy that succeeded. */
  readonly onCopy?: (code: string) => boolean | Promise<boolean>;
}

//
// Style.
//

const Frame = tiwi.view`
  flex
  flex-col
  min-w-0
  rounded-xl
  corner-continuous
  bg-surface-3
  border-hairline
  border-line-1
  overflow-hidden
`;

const Header = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
  h-9
  ps-3
  pe-1.5
  border-b
  border-line-0
  shrink-0
`;

const Title = tiwi.text`
  text-xs
  font-medium
  text-primary-solid
  truncate-fade
`;

const Badge = tiwi.view`
  flex
  items-center
  h-[18px]
  px-1.5
  rounded-md
  corner-continuous
  bg-fill-3
`;

const BadgeText = tiwi.text`
  text-[11px]
  leading-[14px]
  font-medium
  text-primary-solid
`;

const Spacer = tiwi.view`
  grow
`;

const NoteBand = tiwi.view`
  px-3
  py-1.5
  border-b
  border-line-0
`;

const Note = tiwi.text`
  text-xs
  text-secondary-solid
  whitespace-normal
`;

const Body = tiwi.view`
  flex
  flex-row
  min-w-0
`;

const Gutter = tiwi.view`
  flex
  flex-col
  items-end
  py-3
  ps-3
  pe-2
  shrink-0
`;

const Scroller = tiwi.scroll`
  grow
  min-w-0
`;

const Lines = tiwi.view`
  flex
  flex-col
  items-start
  py-3
  ps-3
  pe-4
  shrink-0
`;

const Line = tiwi.view`
  flex
  flex-row
  h-5
  shrink-0
`;

const LineNumber = tiwi.text`
  font-mono
  text-code-sm
  text-secondary-solid
  tabular-nums
`;

//
// Component.
//

export const CodeView: FC<CodeViewProps> = props => {
  const { code, language, title, badge, note, hasLineNumbers, label, testID, onCopy } = props;
  const lines: TokenLines = useMemo(() => tokenize(code, language), [code, language]);
  const [isCopied, setIsCopied] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => { if (timer.current) clearTimeout(timer.current); }, []);
  const press = async () => {
    if (!onCopy) return;
    let isOk = false;
    try { isOk = await onCopy(code); } catch { isOk = false; }
    if (!isOk) return;
    if (timer.current) clearTimeout(timer.current);
    setIsCopied(true);
    timer.current = setTimeout(() => setIsCopied(false), COPIED_MS);
  };
  const hasHeader = title || badge || onCopy;
  return (
    <Frame role="region" aria-label={label ?? title} testID={testID}>
      {hasHeader ? (
        <Header>
          {title ? <Title>{title}</Title> : undefined}
          {badge ? <Badge testID={testID && `${testID}-badge`}><BadgeText>{badge}</BadgeText></Badge> : undefined}
          <Spacer />
          {onCopy ? (
            <Button variant="light" isBare size="small" icon={isCopied ? check : copy} onPress={press} testID={testID && `${testID}-copy`}>
              {isCopied ? <Tr>Copied</Tr> : <Tr>Copy</Tr>}
            </Button>
          ) : undefined}
        </Header>
      ) : undefined}
      {note ? <NoteBand><Note>{note}</Note></NoteBand> : undefined}
      <Body>
        {hasLineNumbers ? (
          <Gutter role="none">
            {lines.map((_, i) => <Line key={i}><LineNumber>{String(i + 1)}</LineNumber></Line>)}
          </Gutter>
        ) : undefined}
        <Scroller horizontal testID={testID && `${testID}-lines`}>
          <Lines>
            {lines.map((line, i) => (
              // A plain element with a whole class string, as the runs (above): one paragraph a line.
              <text key={i} role="none" className="font-mono text-code-sm text-syntax-plain h-5 shrink-0">
                {drawnRuns(line).map((t, j) => run(t.kind, t.text, j))}
              </text>
            ))}
          </Lines>
        </Scroller>
      </Body>
    </Frame>
  );
};

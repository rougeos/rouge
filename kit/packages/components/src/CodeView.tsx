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
import { useEffect, useMemo, useRef, useState } from "react";
import { check, copy } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./Button.tsx";
import { strings } from "./strings.ts";
import { drawnRuns, tokenize, type SyntaxLanguage, type TokenKind, type TokenLines } from "./syntax.ts";

export type { SyntaxLanguage, TokenKind, Token, TokenLines } from "./syntax.ts";
export { drawnRuns, tokenize } from "./syntax.ts";

export interface CodeViewProps {
  /** The source text. Tokenized once per text and language (kept), never while drawing. */
  code: string;
  language: SyntaxLanguage;
  /** The header's name for the code ("TSX", "Rust"); without it, and without `badge` and
   *  `onCopy`, there is no header. */
  title?: string;
  /** A short word in a capsule after the title ("Proposed"). */
  badge?: string;
  /** One line under the header, in secondary ink. */
  note?: string;
  /** Numbers in a column before the lines. Off by default. */
  lineNumbers?: boolean;
  /** Puts the text on the clipboard; true (or a promise of true) once it is there. With it, the
   *  header shows a Copy button that reads "Copied" for 1.5 s after a copy that succeeded. */
  onCopy?: (code: string) => boolean | Promise<boolean>;
  /** The accessible name; default: the title. */
  label?: string;
  testID?: string;
}

/** How long the Copy button reads "Copied" (components.md, the copy pattern). */
export const COPIED_MS = 1500;

const Frame = tiwi.view`
  flex flex-col min-w-0 rounded-xl corner-continuous bg-surface-3 border-hairline border-line-1 overflow-hidden
`;
const Header = tiwi.view`flex flex-row items-center gap-2 h-9 ps-3 pe-1.5 border-b border-line-0 shrink-0`;
const Title = tiwi.text`text-xs font-medium text-primary-solid truncate`;
const Badge = tiwi.view`flex items-center h-[18px] px-1.5 rounded-md corner-continuous bg-fill-3`;
const BadgeText = tiwi.text`text-[11px] leading-[16px] font-medium text-primary-solid`;
const Spacer = tiwi.view`grow`;
const NoteBand = tiwi.view`px-3 py-1.5 border-b border-line-0`;
const Note = tiwi.text`text-xs text-secondary-solid whitespace-normal`;
const Body = tiwi.view`flex flex-row min-w-0`;
const Gutter = tiwi.view`flex flex-col items-end py-3 ps-3 pe-2 shrink-0`;
const Lines = tiwi.view`flex flex-col items-start py-3 ps-3 pe-4 shrink-0`;
const Line = tiwi.view`flex flex-row h-5 shrink-0`;
const LineNumber = tiwi.text`font-mono text-code-sm text-tertiary-solid tabular-nums`;
/** One run of a line, in its kind's ink. Plain elements with whole class strings rather than a
 *  styled component: a page of code is a thousand runs or more, and a styled component's render
 *  per run doubled the time to show one (the canvas's switch check, T148). */
function run(kind: TokenKind, text: string, key: number) {
  switch (kind) {
    case "keyword": return <text key={key} className="font-mono text-code-sm shrink-0 text-syntax-keyword">{text}</text>;
    case "string": return <text key={key} className="font-mono text-code-sm shrink-0 text-syntax-string">{text}</text>;
    case "number": return <text key={key} className="font-mono text-code-sm shrink-0 text-syntax-number">{text}</text>;
    case "comment": return <text key={key} className="font-mono text-code-sm shrink-0 text-syntax-comment">{text}</text>;
    case "type": return <text key={key} className="font-mono text-code-sm shrink-0 text-syntax-type">{text}</text>;
    case "function": return <text key={key} className="font-mono text-code-sm shrink-0 text-syntax-function">{text}</text>;
    case "tag": return <text key={key} className="font-mono text-code-sm shrink-0 text-syntax-tag">{text}</text>;
    case "attribute": return <text key={key} className="font-mono text-code-sm shrink-0 text-syntax-attribute">{text}</text>;
    case "punctuation": return <text key={key} className="font-mono text-code-sm shrink-0 text-syntax-punctuation">{text}</text>;
    default: return <text key={key} className="font-mono text-code-sm shrink-0 text-syntax-plain">{text}</text>;
  }
}

function useCopy(code: string, onCopy: CodeViewProps["onCopy"]) {
  const [copied, setCopied] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  useEffect(() => () => { if (timer.current) clearTimeout(timer.current); }, []);
  const press = async () => {
    if (!onCopy) return;
    let ok = false;
    try { ok = await onCopy(code); } catch { ok = false; }
    if (!ok) return;
    if (timer.current) clearTimeout(timer.current);
    setCopied(true);
    timer.current = setTimeout(() => setCopied(false), COPIED_MS);
  };
  return { copied, press };
}

export function CodeView({ code, language, title, badge, note, lineNumbers, onCopy, label, testID }: CodeViewProps) {
  const lines: TokenLines = useMemo(() => tokenize(code, language), [code, language]);
  const { copied, press } = useCopy(code, onCopy);
  const header = title || badge || onCopy;
  return (
    <Frame role="region" aria-label={label ?? title} testID={testID}>
      {header ? (
        <Header>
          {title ? <Title>{title}</Title> : null}
          {badge ? <Badge testID={testID && `${testID}-badge`}><BadgeText>{badge}</BadgeText></Badge> : null}
          <Spacer />
          {onCopy ? (
            <Button variant="light" bare size="small" icon={copied ? check : copy} onPress={press} testID={testID && `${testID}-copy`}>
              {copied ? strings.copied : strings.copy}
            </Button>
          ) : null}
        </Header>
      ) : null}
      {note ? <NoteBand><Note>{note}</Note></NoteBand> : null}
      <Body>
        {lineNumbers ? (
          <Gutter role="none">
            {lines.map((_, i) => <Line key={i}><LineNumber>{String(i + 1)}</LineNumber></Line>)}
          </Gutter>
        ) : null}
        <scroll horizontal className="grow min-w-0" testID={testID && `${testID}-lines`}>
          <Lines>
            {lines.map((line, i) => (
              <view key={i} role="none" className="flex flex-row h-5 shrink-0">
                {drawnRuns(line).map((t, j) => run(t.kind, t.text, j))}
              </view>
            ))}
          </Lines>
        </scroll>
      </Body>
    </Frame>
  );
}

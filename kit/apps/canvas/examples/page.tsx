// The layout of the code examples' pages: a title, a sentence, the live result, and the code in
// TSX and Rust side by side, each labeled with what it is (catalog.ts).
import type { ReactNode } from "react";
import { CodeView } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { ExampleInfo } from "./catalog.ts";
import { copyText } from "./clipboard.ts";
import { shown } from "./region.ts";

/** One page's width: two code columns of about 88 characters each. */
export const PAGE_WIDTH = 1440;

export const PageFrame = tiwi.view`flex flex-col gap-10 p-10 bg-surface-1`;
export const PageTitle = tiwi.text`text-xl font-semibold text-primary`;
export const Prose = tiwi.text`text-sm text-secondary whitespace-normal`;
export const Heading = tiwi.text`text-lg font-semibold text-primary`;
const Section = tiwi.view`flex flex-col gap-4`;
const Live = tiwi.view`flex flex-row items-center justify-center p-8 min-h-32 rounded-xl corner-continuous bg-surface-2 border border-line-0`;
const Columns = tiwi.view`flex flex-row items-start gap-4`;
const Column = tiwi.view`flex flex-col flex-1 min-w-0`;
const NotDesigned = tiwi.view`flex flex-col gap-2 p-4 rounded-xl corner-continuous bg-surface-3 border-hairline border-line-1`;
const Label = tiwi.text`text-xs font-medium text-primary-solid`;
const Aside = tiwi.text`text-xs text-secondary whitespace-normal`;

export const RUST_LABEL = {
  compiled: "Rust, compiled",
  proposed: "Rust, proposed (not built)",
  none: "Rust: not designed",
} as const;
export const PROPOSED_NOTE = "This interface does not exist yet; this is the design in spec 13 written out.";

export interface ExampleSources {
  /** The live result, rendered from the TSX file shown. */
  live: () => ReactNode;
  /** The TSX file's whole text (a raw import of the same file). */
  tsx: string;
  /** The Rust file's whole text, when there is one. */
  rust?: string;
}

export function Example({ info, sources }: { info: ExampleInfo; sources: ExampleSources }) {
  return (
    <Section testID={`example-${info.id}`}>
      <Heading>{info.title}</Heading>
      <Prose>{info.says}</Prose>
      <Live testID={`example-${info.id}-live`}>{sources.live()}</Live>
      <Columns>
        <Column>
          <CodeView
            code={shown(sources.tsx)}
            language="tsx"
            title="TSX"
            note={`The source of the live result above: apps/canvas/examples/tsx/${info.tsx}`}
            onCopy={copyText}
            testID={`example-${info.id}-tsx`}
          />
        </Column>
        <Column>
          {info.rust === "none" || !sources.rust ? (
            <NotDesigned testID={`example-${info.id}-rust`}>
              <Label>{RUST_LABEL.none}</Label>
              <Aside>{info.missing ?? "Spec 13 says nothing that would decide how this is written in Rust."}</Aside>
            </NotDesigned>
          ) : info.rust === "compiled" ? (
            <CodeView
              code={shown(sources.rust)}
              language="rust"
              title={RUST_LABEL.compiled}
              note={`Built by the workflow: crates/kit-macros/examples/${info.rustFile}`}
              onCopy={copyText}
              testID={`example-${info.id}-rust`}
            />
          ) : (
            <CodeView
              code={shown(sources.rust)}
              language="rust"
              title={RUST_LABEL.proposed}
              badge="Proposed"
              note={PROPOSED_NOTE}
              onCopy={copyText}
              testID={`example-${info.id}-rust`}
            />
          )}
        </Column>
      </Columns>
      {info.aside ? <Aside>{info.aside}</Aside> : null}
    </Section>
  );
}

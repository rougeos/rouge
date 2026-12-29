// A design round's thread (thread.ts), oldest first: each message with who wrote it and when, an
// iteration with its number (the latest one marked), and the agent's states as one quiet line. The
// same component in the task's details and in the panel of the focused canvas, so the owner reads
// one thread wherever they look. Takes the entries; reads and writes nothing.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { logTime } from "./format.ts";
import { t } from "@rouge-kit/intl";
import { latestIteration, type ThreadEntry } from "./thread.ts";

//
// Props.
//

interface ThreadProps {
  readonly entries: readonly ThreadEntry[];
  readonly now: Date;
  readonly offset: number;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  gap-3
`;

const Entry = tiwi(Column)`
  w-full
  gap-1

  ${{
    tone: {
      message: "w-full",
      latest: `
        px-3
        py-2
        rounded-md
        corner-continuous
        bg-fill-1
        border
        border-accent
      `,
      earlier: `
        px-3
        py-2
        rounded-md
        corner-continuous
        bg-fill-1
      `,
    },
  }}
`;

const Head = tiwi(Row)`
  items-baseline
  w-full
  gap-2
`;

const Who = tiwi.text`
  shrink-0
  text-xs
  font-semibold
  text-primary
`;

const Badge = tiwi.text`
  shrink-0
  text-xs
  font-medium

  ${{
    tone: {
      latest: "text-primary",
      earlier: "text-secondary",
    },
  }}
`;

const When = tiwi.text`
  grow
  w-0
  text-xs
  text-secondary
  truncate
`;

const First = tiwi.text`
  select-text
  w-full
  whitespace-normal
  text-sm
  text-primary
`;

const Further = tiwi(Row)`
  items-start
  w-full
  gap-1.5
  ps-1
`;

const Dot = tiwi.text`
  shrink-0
  text-sm
  text-secondary
`;

const FurtherText = tiwi.text`
  select-text
  grow
  w-0
  whitespace-normal
  text-sm
  text-primary
`;

const State = tiwi.text`
  select-text
  w-full
  whitespace-normal
  text-xs
  text-secondary
`;

//
// Component.
//

export const Thread: FC<ThreadProps> = props => {
  const { entries, now, offset, testID } = props;
  const latest = latestIteration(entries);

  return (
    <Layout role="list" aria-label={t`Design Round`} testID={testID}>
      {entries.map((e, i) => {
        const who = e.who === "owner" ? t.string`You` : t.string`Agent`;
        const when = logTime(e.at, now, offset);
        if (e.kind === "state") {
          return (
            <State key={i} role="listitem" testID={`${testID}-${i}`}>{`${who} · ${e.lines.join(" ")} · ${when}`}</State>
          );
        }
        const isLatest = e.kind === "iteration" && e.iteration === latest;
        const tone = e.kind !== "iteration" ? "message" : isLatest ? "latest" : "earlier";
        const badge = e.kind === "iteration" && e.iteration != null
          ? (isLatest ? t.string`Iteration ${e.iteration} · Latest` : t.string`Iteration ${e.iteration}`)
          : undefined;
        return (
          <Entry key={i} role="listitem" aria-label={[who, badge, when, ...e.lines].filter(Boolean).join(", ")} $tone={tone} testID={`${testID}-${i}`}>
            <Head role="none">
              <Who>{who}</Who>
              {badge !== undefined ? <Badge $tone={isLatest ? "latest" : "earlier"} testID={`${testID}-${i}-badge`}>{badge}</Badge> : null}
              <When>{when}</When>
            </Head>
            <First testID={`${testID}-${i}-first`}>{e.lines[0] ?? ""}</First>
            {e.lines.slice(1).map((line, j) => (
              <Further key={j} role="none">
                <Dot>•</Dot>
                <FurtherText>{line}</FurtherText>
              </Further>
            ))}
          </Entry>
        );
      })}
    </Layout>
  );
};

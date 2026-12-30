// One area's report of a day, under the day's picker of areas (reportDay.tsx): the report drawn
// from its Markdown as a task's text is (markdown.tsx), with the ids of tasks as links. A report whose fields are missing or wrong is drawn all the same,
// under a quiet line saying what is wrong; an area that wrote none says so.
import { tiwi } from "@rouge-kit/style";
import { info } from "@rouge-kit/icons";
import { Column, Icon, Row } from "@rouge-kit/components";
import type { FC } from "react";
import { Tr } from "@rouge-kit/intl";
import { Markdown, type TaskLinks } from "./markdown.tsx";

//
// Props.
//

interface ReportSectionProps {
  /** The area's name, `Kit`. */
  readonly name: string;
  /** The report's Markdown; none when the area wrote no report that day. */
  readonly body: string | undefined;
  /** What is wrong with the report's fields, in a sentence. */
  readonly problem: string | undefined;
  readonly taskLinks: TaskLinks;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  select-text
  w-full
  gap-3
`;

const None = tiwi.text`
  w-full
  whitespace-normal
  text-xs
  text-secondary
`;

const Note = tiwi(Row)`
  items-start
  w-full
  gap-1.5
  text-secondary
`;

const NoteText = tiwi.text`
  grow
  w-0
  whitespace-normal
  text-xs
  text-secondary
`;

const NoteIcon = tiwi.view`
  shrink-0
  pt-px
`;

//
// Component.
//

export const ReportSection: FC<ReportSectionProps> = props => {
  const { name, body, problem, taskLinks, testID } = props;
  return (
    <Layout role="none" testID={testID}>
      {body === undefined ? (
        <None role="status" testID={`${testID}-none`}><Tr>No report from {name} for this day.</Tr></None>
      ) : null}
      {problem ? (
        <Note role="status" testID={`${testID}-problem`}>
          <NoteIcon role="none"><Icon icon={info} size={13} /></NoteIcon>
          <NoteText><Tr>{problem} It is shown as written.</Tr></NoteText>
        </Note>
      ) : null}
      {body !== undefined ? <Markdown source={body} taskLinks={taskLinks} testID={`${testID}-body`} /> : null}
    </Layout>
  );
};

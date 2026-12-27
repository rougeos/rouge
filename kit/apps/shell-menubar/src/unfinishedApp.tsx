// One app in the question before a session ends: which it is, and what it says it is doing.
import type { FC } from "react";
import { AppIcon, Column, Icon, Row } from "@rouge-kit/components";
import { appWindow } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { UnfinishedWork } from "./useSessionEnd.ts";

//
// Props.
//

interface UnfinishedAppProps {
  readonly work: UnfinishedWork;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-2
`;

const Texts = tiwi(Column)`
  shrink
`;

const Name = tiwi.text`
  text-xs
  font-medium
  text-primary
  truncate
`;

const Summary = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const UnfinishedApp: FC<UnfinishedAppProps> = props => {
  const { work } = props;

  return (
    <Layout role="group" aria-label={work.name}>
      <AppIcon icon={work.icon} size={32} standIn={<Icon icon={appWindow} size={32} stroke={1} />} />
      <Texts role="none">
        <Name>{work.name}</Name>
        {work.isNotResponding ? (
          <Summary>
            <Tr>Not responding. It closes without saving.</Tr>
          </Summary>
        ) : (
          work.summaries.map((summary, i) => <Summary key={i}>{summary}</Summary>)
        )}
      </Texts>
    </Layout>
  );
};

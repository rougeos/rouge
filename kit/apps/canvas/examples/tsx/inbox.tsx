// example:start
import { useState, type FC } from "react";
import { Column, Row } from "@rouge-kit/components";
import { TemplateList, when } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

interface Message {
  readonly id: number;
  readonly from: string;
  readonly subject: string;
  readonly isUnread: boolean;
}

//
// Constants.
//

const MESSAGES: Message[] = Array.from({ length: 10_000 }, (_, i) => ({
  id: i + 1,
  from: ["Ada", "Grace", "Alan", "Barbara"][i % 4],
  subject: `Weekly report ${i + 1}`,
  isUnread: i % 3 === 0,
}));

//
// Style.
//

const Layout = tiwi(Column)`
  gap-2
`;

const ListFrame = tiwi(Column)`
  w-96
  h-56
  rounded-lg
  corner-continuous
  bg-surface-1
`;

const MessageRow = tiwi(Row)`
  items-center
  gap-2
  h-8
  px-3
`;

const Dot = tiwi.view`
  size-2
  rounded-full
  bg-accent
`;

const From = tiwi.text`
  w-20
  text-xs
  text-primary
  truncate

  ${{
    unread: `font-semibold`,
  }}
`;

const Subject = tiwi.text`
  grow
  text-xs
  text-secondary
  truncate
`;

const Status = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

export const Inbox: FC = () => {
  const [opened, setOpened] = useState<number>();

  return (
    <Layout>
      <ListFrame>
        <TemplateList
          items={MESSAGES}
          keyField="id"
          rowHeight={32}
          className="grow"
          row={(m) => (
            <MessageRow aria-label={m.subject} onPress={() => setOpened(m.id)}>
              {when(m.isUnread, <Dot />)}
              <From $unread={m.isUnread}>{m.from}</From>
              <Subject>{m.subject}</Subject>
            </MessageRow>
          )}
        />
      </ListFrame>
      <Status>{opened ? `Opened message ${opened}` : "Press a row"}</Status>
    </Layout>
  );
};
// example:end

import { useState } from "react";
import { Column, Text } from "@rouge-kit/components";
import { TemplateList, when } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

interface Message { id: number; from: string; subject: string; unread: boolean }

const MESSAGES: Message[] = Array.from({ length: 10_000 }, (_, i) => ({
  id: i + 1,
  from: ["Ada", "Grace", "Alan", "Barbara"][i % 4],
  subject: `Weekly report ${i + 1}`,
  unread: i % 3 === 0,
}));

const MessageRow = tiwi.view`flex flex-row items-center gap-2 h-8 px-3`;
const Dot = tiwi.view`size-2 rounded-full bg-accent`;
const From = tiwi.text`w-20 text-xs text-primary truncate ${{ unread: "font-semibold" }}`;
const Subject = tiwi.text`grow text-xs text-secondary truncate`;

export function Inbox() {
  const [opened, setOpened] = useState<number | null>(null);
  return (
    <Column $gap="2">
      <TemplateList
        items={MESSAGES}
        keyField="id"
        rowHeight={32}
        className="w-96 h-56 rounded-lg corner-continuous bg-surface-1"
        row={(m) => (
          <MessageRow aria-label={m.subject} onPress={() => setOpened(m.id)}>
            {when(m.unread, <Dot />)}
            <From $unread={m.unread}>{m.from}</From>
            <Subject>{m.subject}</Subject>
          </MessageRow>
        )}
      />
      <Text $tone="secondary">{opened ? `Opened message ${opened}` : "Press a row"}</Text>
    </Column>
  );
}

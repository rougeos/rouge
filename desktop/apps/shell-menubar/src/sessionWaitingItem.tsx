// The bar's item while an end that was chosen waits for an app (T2200): a dialog would dim the very
// window that has a question of its own to ask, so the wait stands here, with the two ways to end it.
import type { FC } from "react";
import { Pressable, Row } from "@rouge-kit/components";
import { select, t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { useSessionEnd } from "./useSessionEnd.ts";

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  shrink
  gap-2
  px-2
  motion-resize
`;

const Message = tiwi.text`
  shrink
  text-xs
  text-white/90
  truncate
`;

const Action = tiwi(Pressable)`
  flex
  flex-row
  shrink-0
  items-center
  h-5
  px-2
  rounded-full
  bg-white/15
  active:bg-white/30
  focus-visible:ring-2
  ring-focus-ring
`;

const ActionLabel = tiwi.text`
  text-xs
  text-white/90
`;

//
// Component.
//

export const SessionWaitingItem: FC = () => {
  const { waiting, cancel, endAnyway } = useSessionEnd();
  if (!waiting) {
    return undefined;
  }
  const { end, appName } = waiting;
  const anyway = t.string`${select(end, { restart: "Restart Anyway", shutDown: "Shut Down Anyway", other: "Sign Out Anyway" })}`;
  // A program that is no app has no name to say.
  const message = appName
    ? t.string`${select(end, { restart: "Restart", shutDown: "Shut Down", other: "Sign Out" })} is waiting for ${appName}`
    : t.string`${select(end, { restart: "Restart is waiting for a program", shutDown: "Shut Down is waiting for a program", other: "Sign Out is waiting for a program" })}`;

  return (
    <Layout role="status" aria-label={message}>
      <Message>{message}</Message>
      <Action label={t`Cancel`} onPress={cancel}>
        <ActionLabel>
          <Tr>Cancel</Tr>
        </ActionLabel>
      </Action>
      <Action label={anyway} onPress={endAnyway}>
        <ActionLabel>{anyway}</ActionLabel>
      </Action>
    </Layout>
  );
};

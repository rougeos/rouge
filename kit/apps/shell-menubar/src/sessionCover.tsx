// What covers the screen once a sign-out, a restart or a shutdown has begun (T2200): the login
// service or the service manager has taken it, and the programs are ending.
import type { FC } from "react";
import { Column, Spinner } from "@rouge-kit/components";
import { select, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { useSessionEnd } from "./useSessionEnd.ts";

//
// Style.
//

const Cover = tiwi(Column)`
  absolute
  inset-0
  items-center
  justify-center
  gap-3
  bg-black
`;

const Message = tiwi.text`
  text-sm
  text-white/90
`;

//
// Component.
//

export const SessionCover: FC = () => {
  const { begun } = useSessionEnd();
  if (!begun) {
    return undefined;
  }
  const message = t.string`${select(begun, { restart: "Restarting…", shutDown: "Shutting Down…", other: "Signing Out…" })}`;

  return (
    <Cover role="status" aria-label={message} takesPointer>
      <Spinner tone="accent" />
      <Message>{message}</Message>
    </Cover>
  );
};

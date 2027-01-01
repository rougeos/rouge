// The line under Updates that says what a check found, and when it last looked (T2982).
import type { FC } from "react";
import { Row, Spinner } from "@rouge-kit/components";
import { formatDate, formatTime, plural, t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { UpdateCheckController } from "./useUpdateCheck.ts";

//
// Props.
//

interface CheckStatusProps {
  readonly status: UpdateCheckController["status"];
  readonly checkedAt: number | undefined;
  readonly count: number;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-2
`;

const Message = tiwi.text`
  text-[14px]
  leading-5
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const CheckStatus: FC<CheckStatusProps> = props => {
  const { status, checkedAt, count } = props;
  const now = new Date();
  const at = checkedAt === undefined ? undefined : new Date(checkedAt);
  const time = at && formatTime(at);
  const date = at && formatDate(at, { month: "short", day: "numeric" });
  const last = !at ? undefined : at.toDateString() === now.toDateString()
    ? t`Last checked today at ${time}.` : t`Last checked ${date} at ${time}.`;
  const minutes = at ? Math.floor((now.getTime() - at.getTime()) / 60_000) : 0;
  const ago = minutes < 1 ? t`Checked just now.`
    : t`${plural(minutes, { one: "Checked # minute ago.", other: "Checked # minutes ago." })}`;

  if (status === "checking") {
    return (
      <Layout role="status">
        <Spinner size={16} isImmediate />
        <Message><Tr>Checking for updates…</Tr></Message>
      </Layout>
    );
  }

  const message = status === "found" ? t`${plural(count, { one: "# update found.", other: "# updates found." })}`
    : status === "current" ? ago
    : status === "recent" ? t`${ago} Try again in a few minutes.`
    : status === "offline" ? t`You’re offline. Try again when you’re connected.`
    : status === "unreachable" ? t`Some app sources didn’t answer. Try again later.`
    : last;

  return (
    <>
      {message && <Message role="status">{message}</Message>}
      {(status === "offline" || status === "unreachable") && last && <Message>{last}</Message>}
    </>
  );
};

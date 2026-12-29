// The sign-in screen once the computer restarts or shuts down (T2455): nobody can sign in any more, so in the place
// of the person and the field there is what happens, alone under the time.
import type { FC } from "react";
import { Column } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { LockPrompt } from "@rouge-kit/lock-look";
import { tiwi } from "@rouge-kit/style";
import type { LockStart } from "./lockLine.ts";
import { useHeard } from "./useHeard.ts";

//
// Props.
//

interface LockGoingProps {
  readonly what: LockStart;
  /** From the display's top. */
  readonly top: number;
}

//
// Style.
//

const Across = tiwi(Column)`
  absolute
  items-center
`;

//
// Component.
//

export const LockGoing: FC<LockGoingProps> = props => {
  const { what, top } = props;
  const message = what === "restart" ? t`Restarting…` : t`Shutting down…`;
  useHeard(message);

  // `abs`: start, top, end, bottom.
  return (
    <Across role="none" style={{ abs: [0, top, 0, null] }}>
      <LockPrompt message={message}>{undefined}</LockPrompt>
    </Across>
  );
};

import type {FC} from "react";
import tiwi from "tiwi";
import {useRfdsTranslations} from "../i18n/messages/rfds";
import type {RfdsKey} from "../i18n/messages/rfds";
import type {RfdStatus} from "../lib/rfds";

//
// Constants.
//

const STATUS_LABEL_KEYS: Record<RfdStatus, RfdsKey> = {
  decided: "rfds.status.decided",
  refined: "rfds.status.refined",
  superseded: "rfds.status.superseded",
  reversed: "rfds.status.reversed",
};

//
// Props.
//

interface RfdStatusBadgeProps {
  readonly status: RfdStatus;
}

//
// Style.
//

const Badge = tiwi.span`
  border-line-0
  bg-surface-2
  inline-flex
  shrink-0
  items-center
  gap-1.5
  rounded-full
  border
  px-2.5
  py-0.5
  text-xs
  font-medium

  ${{
    status: {
      decided: `
        text-positive
      `,
      refined: `
        text-warning
      `,
      superseded: `
        text-secondary
      `,
      reversed: `
        text-danger
      `,
    },
  }}
`;

const Dot = tiwi.span`
  h-1.5
  w-1.5
  shrink-0
  rounded-full

  ${{
    status: {
      decided: `
        bg-positive
      `,
      refined: `
        bg-warning
      `,
      superseded: `
        bg-fill-5
      `,
      reversed: `
        bg-danger
      `,
    },
  }}
`;

//
// Component.
//

export const RfdStatusBadge: FC<RfdStatusBadgeProps> = props => {
  const {status} = props;
  const t = useRfdsTranslations();

  return (
    <Badge $status={status}>
      <Dot $status={status} aria-hidden="true" />
      <span>{t(STATUS_LABEL_KEYS[status])}</span>
    </Badge>
  );
};

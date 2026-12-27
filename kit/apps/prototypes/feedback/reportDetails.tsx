// What goes with a report besides the words and the picture (T1902): one line that says it, which
// opens to show each value in full, each of them left out with its box, and an address for an
// answer if the person wants one.
import { useState, type FC } from "react";
import { Checkbox, Column, Icon, Pressable, TextInput } from "@rouge-kit/components";
import { chevronDown, chevronRight } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { DetailId } from "./useReport.ts";

//
// Constants.
//

// Made up: what the computer of the prototype would say of itself.
const detailsOf = (quitApp: string | undefined): readonly { readonly id: DetailId; readonly short: string; readonly full: string }[] => [
  { id: "system", short: "Rouge 0.1 (35)", full: "Rouge 0.1, build 35" },
  { id: "computer", short: "Laptop", full: "Laptop, x86_64, 16 GB of memory" },
  quitApp
    ? { id: "app", short: `${quitApp} quit`, full: `App that quit: ${quitApp} 2.1` }
    : { id: "app", short: "Messages", full: "App in front: Messages 0.3" },
];

//
// Props.
//

interface ReportDetailsProps {
  readonly leftOut: readonly DetailId[];
  readonly address: string;
  /** The app that quit, when the report is opened from that notice. */
  readonly quitApp: string | undefined;
  /** Previews only: open. */
  readonly isInitiallyOpen?: boolean;
  readonly testID: string;
  readonly onChangeLeftOut: (leftOut: readonly DetailId[]) => void;
  readonly onChangeAddress: (address: string) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  gap-1
`;

const Line = tiwi(Pressable)`
  flex
  flex-row
  items-center
  min-w-0
  gap-1
  h-6
  rounded-md
  corner-continuous
  text-secondary
  active:bg-fill-2
  focus-visible:ring-2
  ring-focus-ring
`;

const Summary = tiwi.text`
  text-xs
  truncate
`;

const Opened = tiwi(Column)`
  ps-4
`;

const Address = tiwi(Column)`
  pt-1.5
`;

//
// Component.
//

export const ReportDetails: FC<ReportDetailsProps> = props => {
  const { leftOut, address, quitApp, isInitiallyOpen, testID, onChangeLeftOut, onChangeAddress } = props;
  const [isOpen, setIsOpen] = useState(!!isInitiallyOpen);
  const details = detailsOf(quitApp);
  const sent = details.filter(d => !leftOut.includes(d.id)).map(d => d.short).join(", ");

  return (
    <Layout role="none">
      <Line label={sent ? t`Sent with it: ${sent}` : t`Nothing else is sent`} aria-expanded={isOpen} testID={testID} onPress={() => setIsOpen(!isOpen)}>
        <Icon icon={isOpen ? chevronDown : chevronRight} size={12} />
        <Summary>{sent ? t`Sent with it: ${sent}` : t`Nothing else is sent`}</Summary>
      </Line>
      {isOpen ? (
        <Opened role="group" aria-label={t`What is sent with it`}>
          {details.map(d => (
            <Checkbox
              key={d.id}
              size="small"
              isChecked={!leftOut.includes(d.id)}
              testID={`${testID}-${d.id}`}
              onChange={isChecked => onChangeLeftOut(isChecked ? leftOut.filter(id => id !== d.id) : [...leftOut, d.id])}
            >
              {d.full}
            </Checkbox>
          ))}
          <Address role="none">
            <TextInput size="small" label={t`Address for an answer`} placeholder={t`Email, if you want an answer`} spelling="off" value={address} testID={`${testID}-address`} onChange={onChangeAddress} />
          </Address>
        </Opened>
      ) : null}
    </Layout>
  );
};

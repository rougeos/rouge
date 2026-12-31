// What goes with a report besides the words and the picture (T1902): a plain list of each value as
// it is sent, with nothing to switch off (the owner, 2026-12-31: "Don't allow checking/unchecking
// the details, just show what will be sent"), and an address for an answer if the person wants one.
import type { FC } from "react";
import { Column, TextInput } from "@rouge-kit/components";
import { Tr, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

// Made up: what the computer of the prototype would say of itself.
const detailsOf = (quitApp: string | undefined): readonly string[] => [
  "Rouge 0.1, build 35",
  "Laptop, x86_64, 16 GB of memory",
  quitApp ? `App that quit: ${quitApp} 2.1` : "App in front: Messages 0.3",
];

//
// Props.
//

interface ReportDetailsProps {
  readonly address: string;
  /** The app that quit, when the report is opened from that notice. */
  readonly quitApp: string | undefined;
  readonly testID: string;
  readonly onChangeAddress: (address: string) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  gap-1
`;

const Heading = tiwi.text`
  text-xs
  font-semibold
`;

const Detail = tiwi.text`
  text-xs
  text-secondary
  truncate
`;

const Address = tiwi(Column)`
  pt-1.5
`;

//
// Component.
//

export const ReportDetails: FC<ReportDetailsProps> = props => {
  const { address, quitApp, testID, onChangeAddress } = props;

  return (
    <Layout role="group" aria-label={t`Also sent with your report`} testID={testID}>
      <Heading><Tr>Also sent with your report</Tr></Heading>
      {detailsOf(quitApp).map(detail => <Detail key={detail}>{detail}</Detail>)}
      <Address role="none">
        <TextInput size="small" label={t`Address for an answer`} placeholder={t`Email, if you want an answer`} spelling="off" value={address} testID={`${testID}-address`} onChange={onChangeAddress} />
      </Address>
    </Layout>
  );
};

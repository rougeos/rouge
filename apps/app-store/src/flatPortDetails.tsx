import type { FC } from "react";
import { Column } from "@rouge-kit/components";
import { formatDate, languageTag, Select, t, Tr, useLocale } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { FlatPortValidation } from "./listings.ts";

//
// Props.
//

interface FlatPortDetailsProps {
  readonly validation: FlatPortValidation;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  gap-2
`;

const Heading = tiwi.text`
  text-[19px]
  leading-6
  text-primary
  font-bold
  whitespace-normal
`;

const Body = tiwi.text`
  text-[14px]
  leading-5
  text-primary
  whitespace-normal
`;

const Meta = tiwi.text`
  text-[13px]
  leading-[18px]
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const FlatPortDetails: FC<FlatPortDetailsProps> = props => {
  const { validation } = props;
  const { wayland, sandbox, tested } = validation;
  const { language } = useLocale();
  const list = new Intl.ListFormat(languageTag(language));
  const disclosures = list.format(validation.disclosures
    .filter(code => code !== "xwayland-required" || wayland !== "xwayland-required")
    .map(code => {
      switch (code) {
        case "secret-service-keyring": return t.string`password keyring access`;
        case "documents-folder-access": return t.string`Documents folder access`;
        case "pictures-folder-access": return t.string`Pictures folder access`;
        case "videos-folder-access": return t.string`Videos folder access`;
        case "music-folder-access": return t.string`Music folder access`;
        case "media-folders-access": return t.string`media folder access`;
        case "direct-camera-v4l2": return t.string`direct camera access (V4L2)`;
        case "usb-license-dongle": return t.string`USB license key`;
        case "xwayland-required": return t.string`XWayland requirement`;
        case "proprietary-extra-data": return t.string`additional proprietary data`;
        default: return t.string`unrecognized disclosure`;
      }
    }));
  const { tier, version } = tested ?? {};
  const architectures = tested && list.format(tested.architectures);
  // The catalog records a calendar day. A local time zone could shift it back a day.
  const date = tested && formatDate(new Date(tested.date), { month: "short", day: "numeric", year: "numeric" }, "UTC");

  return (
    <Layout>
      <Heading role="heading"><Tr>FlatPort Report</Tr></Heading>
      {tier && version && architectures && date && (
        <Body>
          <Tr>
            In its last hardware test ({date}), FlatPort rated version {version} <Select
              value={tier} gold="Gold" silver="Silver" other="Compatible" /> on {architectures}.
          </Tr>
        </Body>
      )}
      <Body>
        <Tr>
          <Select value={wayland} native="Native Wayland" other="Requires XWayland" /> · <Select
            value={sandbox} strict="Strict sandbox" other="Sandbox with disclosed exceptions" />
        </Tr>
      </Body>
      {!!disclosures && <Meta><Tr>Disclosures — {disclosures}</Tr></Meta>}
    </Layout>
  );
};

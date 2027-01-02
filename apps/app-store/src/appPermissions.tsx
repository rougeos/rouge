import { useState, type FC } from "react";
import { Column, Icon, Row, Section, SectionPart, SectionRow } from "@rouge-kit/components";
import { activity, bell, camera, folder, globe, layers, mapPin, mic, userRoundCheck, volume2, type Icon as IconData } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { folderAccessWords } from "@rouge-kit/system";
import type { AppUses } from "./appDetails.ts";
import { PermissionsDialog } from "./permissionsDialog.tsx";

//
// Props.
//

interface AppPermissionsProps {
  /** Undefined: the source did not say. */
  readonly uses: AppUses | undefined;
  readonly isInstalled: boolean;
}

//
// Style.
//

const Group = tiwi(Column)`
  gap-2
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Line = tiwi(Row)`
  items-start
  gap-controls
`;

const Glyph = tiwi.view`
  shrink-0
  text-secondary
`;

const Words = tiwi.text`
  flex-1
  min-w-0
  text-xs
  text-primary
  whitespace-normal
`;

//
// Component.
//

const GLYPH: Readonly<Record<string, IconData>> = {
  files: folder, camera, microphone: mic, reauthentication: userRoundCheck, location: mapPin, notifications: bell,
  background: activity,  network: globe, sound: volume2, other: layers,
};

/** In the words of the question at an app's first start, and with its pictures (T2882). */
function wordsOf(what: string, uses: AppUses): Text {
  switch (what) {
    case "files": {
      const { sentence, names } = folderAccessWords(uses.folders);
      return names === undefined ? sentence : `${sentence}\n${names}`;
    }
    case "camera": return t`Record video with the camera`;
    case "microphone": return t`Record sound with the microphone`;
    case "reauthentication": return t`Ask you to confirm it’s you`;
    case "location": return t`Know where you are`;
    case "notifications": return t`Send you notifications`;
    case "background": return t`Keep running when closed`;
    case "network": return t`Use the internet`;
    case "sound": return t`Play sound`;
    default: return t`Talk to other parts of the system`;
  }
}

export const AppPermissions: FC<AppPermissionsProps> = props => {
  const { uses, isInstalled } = props;
  const [isListed, setListed] = useState(false);
  const groups = uses ? [
    { id: "asks", caption: t`Asks you first`, items: uses.asks },
    { id: "has", caption: t`Without asking`, items: uses.has },
  ].filter(group => group.items.length > 0) : [];

  return (
    <>
      <Section title={t`Permissions`} testID="app-permissions">
        {groups.map(({ id, caption, items }) => (
          <SectionPart key={id}>
            <Group role="group" aria-label={caption}>
              <Caption>{caption}</Caption>
              {items.map(what => (
                <Line key={what}>
                  <Glyph role="none"><Icon icon={GLYPH[what] ?? layers} size={16} stroke={1.75} /></Glyph>
                  <Words>{wordsOf(what, uses!)}</Words>
                </Line>
              ))}
            </Group>
          </SectionPart>
        ))}
        {!groups.length && <SectionRow label={uses ? t`Needs no permissions` : t`The source doesn’t say`} />}
        {!!uses?.requests.length && <SectionRow label={t`Technical Details`} testID="app-permissions-all" onPress={() => setListed(true)} />}
      </Section>
      {isListed && uses && <PermissionsDialog uses={uses} isInstalled={isInstalled} onClose={() => setListed(false)} />}
    </>
  );
};

import type { FC } from "react";
import { Dialog, Section, SectionRow } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import type { AppUses } from "./appDetails.ts";

//
// Props.
//

interface PermissionsDialogProps {
  readonly uses: AppUses;
  readonly isInstalled: boolean;
  readonly onClose: () => void;
}

//
// Component.
//

/** The plain word for a line of the package. */
function meaningOf(line: string) {
  if (line.startsWith("shared=network")) return t`Internet and local network`;
  if (line.startsWith("sockets=wayland")) return t`Windows on your screen`;
  if (line.startsWith("sockets=pulseaudio")) return t`Sound`;
  if (line.startsWith("devices=dri")) return t`Graphics hardware`;
  if (line.startsWith("filesystems=")) return t`Files`;
  if (line.includes("GeoClue2")) return t`Location`;
  if (line.includes("Notifications")) return t`Notifications`;
  return t`Another app or service`;
}

/** Everything that the package lists, with its own names for it. */
export const PermissionsDialog: FC<PermissionsDialogProps> = props => {
  const { uses, isInstalled, onClose } = props;

  return (
    <Dialog title={t`Technical Details`} confirmLabel={t`Done`} testID="app-permissions-dialog"
      description={!uses.asks.length ? undefined : isInstalled ? t`What you answered is in Settings, under Apps.` : t`You answer the questions when you first open the app.`}
      onConfirm={onClose}>
      <Section>
        {uses.requests.map(line => <SectionRow key={line} label={meaningOf(line)} detail={line.replace(/;$/, "")} />)}
      </Section>
    </Dialog>
  );
};

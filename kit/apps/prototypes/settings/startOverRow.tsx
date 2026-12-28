// One way to start over (T372): what goes and what stays, with an icon that tells the two apart before a
// word is read (owner, 2026-12-28: "I liked when the "start over" options had an icon."), and a button
// that asks first.
import { useState, type FC } from "react";
import { eraser, rotateCcw } from "@rouge-kit/icons";
import { Dialog, SectionRow } from "@rouge-kit/components";
import type { Setting } from "./catalog.ts";
import { AreaTile } from "./areaTile.tsx";
import { DangerButton } from "./dangerButton.tsx";
import { strings } from "./strings.ts";

//
// Constants.
//

const WAYS = {
  "storage.resetMe": { icon: rotateCcw, hue: "amber", button: strings.resetButton, title: strings.resetTitle, body: strings.resetBody, confirm: strings.resetConfirm },
  "storage.erase": { icon: eraser, hue: "red", button: strings.eraseButton, title: strings.eraseTitle, body: strings.eraseBody, confirm: strings.eraseConfirm },
} as const;

//
// Props.
//

interface StartOverRowProps {
  readonly setting: Setting;
  readonly isMarked: boolean;
  readonly testID: string;
}

//
// Component.
//

export const StartOverRow: FC<StartOverRowProps> = props => {
  const { setting, isMarked, testID } = props;
  const [isAsking, setIsAsking] = useState(false);
  const way = WAYS[setting.id as keyof typeof WAYS];

  return (
    <SectionRow label={setting.title} detail={setting.description} picture={<AreaTile icon={way.icon} hue={way.hue} size="medium" />} isMarked={isMarked} testID={testID}>
      <DangerButton label={way.button} testID={`${testID}-button`} onPress={() => setIsAsking(true)} />
      {isAsking ? (
        <Dialog title={way.title} description={way.body} confirmLabel={way.confirm} cancelLabel={strings.cancel} isDestructive testID={`${testID}-dialog`}
          onConfirm={() => setIsAsking(false)} onCancel={() => setIsAsking(false)} />
      ) : null}
    </SectionRow>
  );
};

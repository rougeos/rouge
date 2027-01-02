// Appearance, the Wallpaper tab (T372): the one in use, and the ones the system has to choose from,
// in one row that scrolls sideways. A press sets the picture at once. No fade at the row's sides
// (owner, 2027-01-02: "Let's do no scrollfade on wallpapers.").
import { useRef, type FC } from "react";
import { useAccent, useViewSize, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Pressable, Section, SectionPart, SectionRow } from "@rouge-kit/components";
import { t, Tr, type Text } from "@rouge-kit/intl";
import type { wallpaper } from "@rouge-kit/system";
import { Backdrop } from "./backdrop.tsx";
import { DesktopPicture } from "./desktopPicture.tsx";
import { useWallpaper, type Shipped, type WallpaperChoice } from "./useWallpaper.ts";

//
// Constants.
//

// The picture of the one in use: half of a section's row, as the design has it beside the lock
// screen's; the first width until the row is measured.
const FIRST_WIDTH = 548;
const THUMB_W = 144;
const THUMB_H = 90;

//
// Props.
//

export interface WallpaperPageProps {
  readonly wallpaperSettings: typeof wallpaper.settings;
  /** Where the system's pictures are. */
  readonly folder: string;
}

//
// Style.
//

// What is measured: the row as it is given, whatever the picture in it is.
const Room = tiwi(Column)`
  w-full
  min-w-0
  items-center
  gap-1.5
`;

const Preview = tiwi.view`
  relative
  rounded-[10px]
  corner-continuous
  overflow-hidden
`;

const Name = tiwi.text`
  text-xs
  text-primary
`;

const Strip = tiwi.scroll`
  w-full
  rounded-2xl
  corner-continuous
`;

const Pictures = tiwi.view`
  flex
  flex-row
  shrink-0
  gap-1
  p-2
`;

const Choice = tiwi(Pressable)`
  flex
  shrink-0
  p-0.5
  rounded-[11px]
  corner-continuous
  border-2
  border-transparent
  focus-visible:ring-2
  ring-focus-ring

  ${{
    chosen: "border-accent",
  }}
`;

const Thumb = tiwi.view`
  relative
  rounded-lg
  corner-continuous
  overflow-hidden
`;

//
// Component.
//

export const WallpaperPage: FC<WallpaperPageProps> = props => {
  const { wallpaperSettings, folder } = props;
  const { value, offered, chosen, refusal, onChoose } = useWallpaper(wallpaperSettings, folder);
  const accent = useAccent();
  const room = useRef<HostNode>(null);
  const w = Math.floor(((useViewSize(room)?.width ?? FIRST_WIDTH) - 12) / 2);
  const h = Math.round(w * 0.6);

  if (value.kind !== "value" || !onChoose) {
    return (
      <Section testID="settings-wallpaper">
        <SectionRow label={value.kind === "noService" ? t`Wallpaper settings unavailable` : t`Wallpaper unknown`}
          testID="settings-wallpaper-status" />
      </Section>
    );
  }

  const { picture, choice } = value.value;
  const names: Record<Shipped, Text> = {
    Sunset: t`Sunset`, Glacier: t`Glacier`, Spectrum: t`Spectrum`, Fog: t`Fog`, Night: t`Night`,
  };
  const choices: readonly { readonly id: WallpaperChoice; readonly name: Text; readonly path: string | undefined }[] = [
    ...(offered ?? []).map(one => ({ id: one.name, name: names[one.name], path: one.path })),
    { id: "gradient", name: t`Gradient`, path: undefined },
  ];
  const note = refusal === undefined ? undefined
    : refusal.kind === "unknown" ? t`The change could not be confirmed.`
    : refusal.kind === "refused" && refusal.detail === "noSpace" ? t`There is not enough room on the disk for this picture.`
    : t`The change could not be saved.`;

  return (
    <>
      <Section note={note} isStatus testID="settings-wallpaper">
        <SectionPart testID="settings-wallpaper-current">
          <Room ref={room} role="none">
            <Preview role="image" aria-label={chosen === undefined ? t`Your desktop’s picture` : choices.find(one => one.id === chosen)?.name}
              style={{ w, h }} testID="settings-wallpaper-preview">
              <DesktopPicture desktop={picture === undefined && choice === "picture" ? undefined : { picture }}
                w={w} h={h} unit={w / 260} isDark={undefined} accent={accent} hasSecondWindow />
            </Preview>
            <Name><Tr>Desktop</Tr></Name>
          </Room>
        </SectionPart>
      </Section>
      {offered !== undefined && (
        <Section title={t`Pictures`} testID="settings-wallpaper-pictures">
          <Strip horizontal testID="settings-wallpaper-strip">
            <Pictures role="radiogroup" aria-label={t`Pictures`} focusGroup focusFollows>
              {choices.map(({ id, name, path }) => {
                const choose = () => onChoose(id);
                return (
                  <Choice key={id} label={name} isPressed={id === chosen} isSelected={id === chosen} keys={["Enter"]} $chosen={id === chosen}
                    testID={`settings-wallpaper-${id}`} onPress={choose} onKeyDown={choose}>
                    <Thumb role="none" style={{ w: THUMB_W, h: THUMB_H }}><Backdrop picture={path} w={THUMB_W} h={THUMB_H} /></Thumb>
                  </Choice>
                );
              })}
            </Pictures>
          </Strip>
        </Section>
      )}
    </>
  );
};

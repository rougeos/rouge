// The wallpapers to pick from (T372): a section for each collection, its pictures in one row that
// scrolls sideways past the panel's edges. A press sets the picture at once.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Pressable, Section, SectionRow } from "@rouge-kit/components";
import { strings } from "./strings.ts";
import { COLLECTIONS } from "./wallpapers.ts";
import { WallpaperArt } from "./wallpaperArt.tsx";

//
// Constants.
//

const W = 144, H = 90;

//
// Props.
//

interface WallpaperCollectionsProps {
  readonly chosen: string;
  readonly testID: string;
  readonly onChoose: (id: string) => void;
}

//
// Style.
//

const Strip = tiwi.scroll`
  scroll-fade
  scroll-fade-5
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

  ${{
    chosen: "border-accent",
  }}
`;

const Picture = tiwi.view`
  relative
  rounded-lg
  corner-continuous
  overflow-hidden
`;

//
// Component.
//

export const WallpaperCollections: FC<WallpaperCollectionsProps> = props => {
  const { chosen, testID, onChoose } = props;

  return COLLECTIONS.map((c, i) => (
    <Section key={c.id} title={c.title} note={i === COLLECTIONS.length - 1 ? strings.standIns : undefined} testID={`${testID}-${c.id}`}>
      {c.wallpapers.length === 0 ? <SectionRow label={strings.noPhotos} testID={`${testID}-${c.id}-none`} /> : <Strip horizontal testID={`${testID}-${c.id}-strip`}>
        <Pictures role="radiogroup" aria-label={c.title}>
          {c.wallpapers.map((p, n) => (
            <Choice key={p.id} label={strings.pictureNamed(c.title, n + 1)} $chosen={p.id === chosen} testID={`${testID}-${p.id}`} onPress={() => onChoose(p.id)}>
              <Picture role="none" style={{ w: W, h: H }}><WallpaperArt id={p.id} w={W} h={H} /></Picture>
            </Choice>
          ))}
        </Pictures>
      </Strip>}
    </Section>
  ));
};

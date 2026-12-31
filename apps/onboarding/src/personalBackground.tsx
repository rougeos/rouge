// Keep gold (or the last picture) until the next picture is drawable at this display's size.
import { useEffect, useState, type FC } from "react";
import { CrossFade } from "@rouge-kit/components";
import { GoldBackground } from "@rouge-kit/lock-look";
import { Image, surfacesHanded } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { SetupWallpaper } from "./setupWallpaper.tsx";

//
// Props.
//

interface PersonalBackgroundProps {
  readonly width: number;
  readonly height: number;
  readonly picture: string | undefined;
  readonly attempt: number;
  readonly isAvailable: boolean;
  readonly isStill: boolean;
  readonly isStrong: boolean;
}

//
// Style.
//

const Screen = tiwi.view`
  absolute
  inset-0
`;

const Backdrop = tiwi.view`
  overflow-hidden
  bg-black
`;

const Loading = tiwi(Image)`
  absolute
  inset-0
`;

//
// Component.
//

export const PersonalBackground: FC<PersonalBackgroundProps> = props => {
  const { width, height, picture, attempt, isAvailable, isStill, isStrong } = props;
  const [hasGold, setGold] = useState(false);
  const [shown, setShown] = useState<{ picture: string | undefined }>();
  useEffect(() => {
    let isHere = true;
    void surfacesHanded().then(() => {
      if (isHere) {
        setGold(true);
      }
    });
    return () => { isHere = false; };
  }, []);

  // An explicit gradient has no file to load. A missing reading must keep the last background.
  const isGradient = isAvailable && !picture;
  useEffect(() => {
    if (isGradient) {
      setShown({ picture: undefined });
    }
  }, [isGradient]);
  // On failure the previous layer stays. The keyed image tries once per choice and
  // is removed before another path's load event can replace the picture.
  const hasWallpaper = hasGold && !!shown;
  return (
    <Screen role="none">
      {isAvailable && picture && picture !== shown?.picture ? (
        <Loading key={attempt + ":" + picture} source={{ path: picture }} isDecorative fit="cover" testID="personal-loading"
          onLoad={() => setShown({ picture })} />
      ) : undefined}
      <CrossFade contentKey={hasWallpaper ? "personal" : "gold"} duration={600} blurFade={12}
        resize="instant" testID="personal-fade">
        <Backdrop role="none" style={{ w: width, h: height }}>
          {hasWallpaper ? (
            <SetupWallpaper picture={shown.picture} />
          ) : (
            <GoldBackground w={width} h={height} color="#f0b100" speed={1} density="medium" light="shafts"
              isSharedClock isHeld={isStill} veil={isStrong ? 0.65 : 0.2} cornerRadius={16} />
          )}
        </Backdrop>
      </CrossFade>
    </Screen>
  );
};

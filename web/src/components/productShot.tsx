import type {FC} from "react";
import tiwi from "tiwi";
import {useLocale} from "../i18n";
import {resolveShot} from "../shots/manifest";
import type {ShotId} from "../shots/manifest";

//
// Props.
//

interface ProductShotProps {
  readonly shotId: ShotId;
  readonly alt: string;
  readonly caption?: string;
  readonly isPriority?: boolean;
  readonly isFramed?: boolean;
}

//
// Style.
//

const Figure = tiwi.figure`
  m-0
  min-w-0
  space-y-2.5
`;

const Frame = tiwi.div`
  overflow-hidden
  rounded-xl

  ${{
    framed: `
      border-line-0
      bg-surface-3
      rounded-2xl
      border
      shadow-sm
    `,
  }}
`;

const ShotImage = tiwi.img`
  h-auto
  w-full
  select-none
`;

const Caption = tiwi.figcaption`
  text-secondary
  text-start
  text-xs
  leading-relaxed
`;

//
// Component.
//

export const ProductShot: FC<ProductShotProps> = props => {
  const {shotId, alt, caption, isPriority = false, isFramed = true} = props;
  const {locale} = useLocale();
  const shot = resolveShot(shotId, locale);
  const loading = isPriority ? "eager" : "lazy";
  const fetchPriority = isPriority ? "high" : undefined;

  return (
    <Figure>
      <Frame $framed={isFramed}>
        <ShotImage
          data-shot-variant="light"
          src={shot.light}
          alt={alt}
          width={shot.width}
          height={shot.height}
          loading={loading}
          decoding="async"
          fetchPriority={fetchPriority}
        />
        <ShotImage
          data-shot-variant="dark"
          src={shot.dark}
          alt={alt}
          width={shot.width}
          height={shot.height}
          loading={loading}
          decoding="async"
          fetchPriority={fetchPriority}
        />
      </Frame>
      {caption !== undefined ? <Caption>{caption}</Caption> : undefined}
    </Figure>
  );
};

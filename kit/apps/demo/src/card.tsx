// A card: a titled panel the screens group their pieces in.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface CardProps {
  readonly title?: string;
  readonly className?: string;
  readonly children: ReactNode;
}

//
// Style.
//

const CardBox = tiwi.view`
  flex
  flex-col
  gap-3
  p-4
  rounded-xl
  bg-surface
  border
  border-line
  shadow-sm
`;

const CardTitle = tiwi.text`
  text-xs
  font-semibold
  tracking-wide
  text-muted
`;

//
// Component.
//

export const Card: FC<CardProps> = props => {
  const { title, className, children } = props;
  return (
    <CardBox className={className}>
      {title ? <CardTitle>{title}</CardTitle> : null}
      {children}
    </CardBox>
  );
};

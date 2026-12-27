import type { FC } from 'react'
import tiwi from 'tiwi'
import { BRAND } from '../brand'

//
// Style.
//

const Label = tiwi.span`
  flex
  items-center
  gap-2
  text-lg
  font-semibold
  tracking-[-0.045em]
  text-primary
`

const Mark = tiwi.svg`
  size-[23px]
  fill-accent
`

//
// Component.
//

export const SiteWordmark: FC = () => (
  <Label>
    <Mark viewBox="0 0 24 24" aria-hidden="true">
      <path d="M2 2h12a7 7 0 0 1 1.8 13.76L22 22h-7l-6-6v-5h5a2 2 0 0 0 0-4H2Z" />
      <path d="M2 9h5v8l-5 5Z" />
    </Mark>
    {BRAND.name}
  </Label>
)

import type { FC } from 'react'
import tiwi from 'tiwi'
import { BRAND, type AudienceId } from '../../brand'
import { useTranslations } from '../../i18n'

//
// Props.
//

interface FactMatrixProps {
  readonly audience: AudienceId
}

//
// Style.
//

const Band = tiwi.section`
  av-band
`

const Matrix = tiwi.div`
  site-frame
  av-matrix
`

const Heading = tiwi.h2`
  av-title
`

const Label = tiwi.h3`
  av-caption
`

const Value = tiwi.p`
  av-value
`

const Body = tiwi.p`
  av-body
`

//
// Component.
//

export const FactMatrix: FC<FactMatrixProps> = props => {
  const { audience } = props
  const t = useTranslations()

  return (
    <Band data-tone={audience === 'windows-switchers' ? 'paper' : 'stone'} aria-labelledby="facts">
      <Matrix>
        <Heading id="facts">{t(`${audience}.matrix`)}</Heading>
        {([0, 1, 2, 3, 4, 5] as const).map(index => (
          <div key={index}>
            <Label>{t(`${audience}.fact${index}.label`)}</Label>
            <Value>{t(`${audience}.fact${index}.value`)}</Value>
            <Body>{t(`${audience}.fact${index}.body`, { brand: BRAND.name })}</Body>
          </div>
        ))}
      </Matrix>
    </Band>
  )
}

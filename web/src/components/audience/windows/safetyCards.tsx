import type { FC } from 'react'
import tiwi from 'tiwi'
import { BRAND } from '../../../brand'
import { useTranslations } from '../../../i18n'
import { LockedPage } from './lockedPage'
import { ScannerCard } from './scannerCard'

//
// Style.
//

const Cards = tiwi.div`
  av-cards
`

const Copy = tiwi.p`
  av-body
`

//
// Component.
//

export const SafetyCards: FC = () => {
  const t = useTranslations()
  const brand = BRAND.name

  return (
    <Cards>
      <div>
        <LockedPage />
        <Copy>{t('windows-switchers.four.story', { brand })}</Copy>
      </div>
      <div>
        <ScannerCard />
        <Copy>{t('windows-switchers.four.more', { brand })}</Copy>
      </div>
    </Cards>
  )
}

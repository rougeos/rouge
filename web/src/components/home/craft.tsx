import type { FC } from 'react'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useLocale } from '../../i18n'

//
// Constants.
//

const TOPICS = ['sleep', 'displays', 'languages', 'account', 'sharing', 'source'] as const

//
// Style.
//

const Section = tiwi.section`
  hv-chapter
  hv-craft
`

const Matrix = tiwi.div`
  site-frame
  hv-matrix
`

const Head = tiwi.div`
  hv-matrix-head
`

const Eyebrow = tiwi.p`
  hv-eyebrow
`

const Heading = tiwi.h2`
  hv-heading
`

const Cell = tiwi.article`
  hv-cell
`

const Title = tiwi.h3`
  hv-title
`

const Copy = tiwi.p`
  hv-body
`

const Decisions = tiwi(Link)`
  hv-link
`

//
// Component.
//

export const Craft: FC = () => {
  const { t, localize } = useLocale()

  return (
    <Section data-header-tone="auto" aria-labelledby="craft-title">
      <Matrix>
        <Head>
          <div>
            <Eyebrow>{t('home.craft.eyebrow')}</Eyebrow>
            <Heading id="craft-title">{t('home.craft.title')}</Heading>
          </div>
          <Copy>{t('home.craft.lead')}</Copy>
        </Head>
        {TOPICS.map(topic => (
          <Cell key={topic}>
            <Eyebrow>{t(`home.craft.${topic}.topic`)}</Eyebrow>
            <Title>{t(`home.craft.${topic}.title`)}</Title>
            <Copy>{t(`home.craft.${topic}.body`, { brand: BRAND.name })}</Copy>
            {topic === 'source' && <Decisions to={localize('/rfds')}>{t('home.hero.decisions')}</Decisions>}
          </Cell>
        ))}
      </Matrix>
    </Section>
  )
}

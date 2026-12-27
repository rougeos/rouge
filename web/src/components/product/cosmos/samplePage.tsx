import type { FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import type { Page } from './demo'
import { SiteIcon } from './siteIcon'

//
// Constants.
//

const SAILINGS = [
  ['202', '08:20', '09:35'],
  ['206', '10:45', '12:00'],
  ['210', '13:30', '14:45'],
  ['214', '16:10', '17:25'],
  ['218', '19:05', '20:20'],
]

//
// Props.
//

interface SamplePageProps {
  readonly page: Page
  readonly isHero: boolean
  readonly onVisit: (page: Page) => void
}

//
// Style.
//

const Bakery = tiwi.div`cx-bakery`
const Masthead = tiwi.div`cx-masthead`
const Photo = tiwi.img`
  cx-photo
  object-cover
`
const Article = tiwi.div`cx-article`
const Recipes = tiwi.div`cx-recipes`
const Recipe = tiwi(Button)`cx-recipe`
const Ferry = tiwi.div`cx-ferry`
const Timetable = tiwi.div`cx-timetable`
const Dates = tiwi.div`cx-dates`
const Schedule = tiwi.table`cx-schedule`
const Message = tiwi.div`cx-message`
const Document = tiwi.div`cx-document`
const Specimen = tiwi.div`cx-type`

//
// Component.
//

export const SamplePage: FC<SamplePageProps> = props => {
  const { page, isHero, onVisit } = props
  const t = useTranslations()

  if (page === 'planning') {
    return (
      <Document>
        <h3>{t('demo.planning')}</h3>
        <ol>
          <li>{t('demo.ship')}</li>
          <li>{t('demo.hire')}</li>
          <li>{t('demo.meetings')}</li>
        </ol>
      </Document>
    )
  }
  if (page === 'type') {
    return (
      <Specimen>
        <strong>Aa</strong>
        <div>{[200, 300, 400, 500, 600, 700].map(weight => (
          <span key={weight} style={{ fontWeight: weight }}>Aa</span>
        ))}</div>
      </Specimen>
    )
  }
  if (page === 'mail' || page === 'booking') {
    const isBooking = page === 'booking'
    return (
      <Message>
        <Masthead><SiteIcon tab="mail" />{t('demo.mail')}</Masthead>
        <h3>{t(isBooking ? 'demo.booking' : 'demo.lunch')}</h3>
        <strong>{t(isBooking ? 'demo.skerry' : 'demo.nell')}</strong>
        {isBooking ? (
          <>
            <p>{t('demo.trip')} · {t('demo.date')} · <strong>16:40</strong></p>
            <p>{t('demo.checkIn')}</p>
          </>
        ) : <p>{t('demo.bring')}</p>}
      </Message>
    )
  }
  if (page === 'timetable') {
    return (
      <Ferry>
        <Masthead><SiteIcon tab="skerry" />{t('demo.skerry')}</Masthead>
        <Photo src="/cosmos/skerry-ferries.webp" width={1280} height={720} alt={t('demo.ferry.alt')} loading="lazy" />
        <Timetable>
          <h3>{t('demo.timetable')}</h3>
          <Dates><span>{t('demo.date')}</span><span>{t('demo.updated')}</span></Dates>
          <Schedule>
            <thead>
              <tr>
                <th>{t('demo.sailing')}</th>
                <th>{t('demo.departs')}</th>
                <th>{t('demo.arrives')}</th>
              </tr>
            </thead>
            <tbody>
              {SAILINGS.map(([number, departs, arrives]) => (
                <tr key={number} data-selected={number === '214'}>
                  <td>{number}</td><td>{departs}</td><td>{arrives}</td>
                </tr>
              ))}
            </tbody>
          </Schedule>
        </Timetable>
      </Ferry>
    )
  }

  return (
    <Bakery data-article={page !== 'kettle'}>
      <Masthead>
        <strong>{t('demo.kettle')}</strong>
        <span>{t('demo.recipes')}</span><span>{t('demo.journal')}</span><span>{t('demo.flour')}</span>
      </Masthead>
      <Photo src="/cosmos/kettle-crumb.webp" width={1280} height={720} alt={t('demo.bread.alt')}
        loading={isHero ? 'eager' : 'lazy'} fetchPriority={isHero ? 'high' : undefined} />
      <Article>
        <h3>{t(page === 'kettle' ? 'demo.loaf' : `demo.${page}`)}</h3>
        {page === 'rye' ? (
          <>
            <p>{t('demo.crumb')}</p>
            <p>{t('demo.starter')}</p>
          </>
        ) : (
          <>
            <p>{t(page === 'kettle' ? 'demo.deck' : 'demo.starter')}</p>
            <Recipes>
              {page === 'kettle' && <Recipe onClick={() => onVisit('sourdough')}>{t('demo.sourdough')}</Recipe>}
              <Recipe onClick={() => onVisit('rye')}>{t('demo.rye')}</Recipe>
            </Recipes>
          </>
        )}
      </Article>
    </Bakery>
  )
}

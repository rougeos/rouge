import { useEffect, useState, type FC } from 'react'
import tiwi from 'tiwi'
import { useLocale } from '../../../i18n'
import { CaretText } from '../../scene/caretText'
import { MenuBar } from '../../scene/menuBar'
import { TimeSwitch } from '../timeSwitch'

//
// Constants.
//

const ITEMS = [
  ['cabinets', 'store', 4800, 4800],
  ['worktop', 'store', 1950, 975],
  ['sink', 'store', 320, 320],
  ['tap', 'hardware', 185, 185],
  ['tiles', 'hardware', 640, 320],
  ['grout', 'hardware', 48, 48],
  ['extractor', 'store', 410, 0],
  ['oven', 'store', 780, 780],
  ['hob', 'store', 390, 0],
  ['paint', 'hardware', 96, 96],
  ['plumber', 'local', 1860, 620],
  ['electrician', 'local', undefined, undefined],
] as const

//
// Style.
//

const Lid = tiwi.div`
  av-lid
`

const Screen = tiwi.div`
  av-screen
`

const Bar = tiwi.div`
  av-bar
`

const Formula = tiwi.div`
  av-formula
`

const Grid = tiwi.table`
  av-grid
`

const Base = tiwi.div`
  av-base
`

//
// Component.
//

export const LidScene: FC = () => {
  const { t, locale } = useLocale()
  const [index, setIndex] = useState(0)
  const [clock, setClock] = useState(0)
  const [isShut, setShut] = useState(false)
  const times = [t('win.friday'), t('win.monday')]
  const format = new Intl.NumberFormat(locale).format

  useEffect(() => {
    if (clock === index || matchMedia('(prefers-reduced-motion: reduce)').matches) {
      setClock(index)
      setShut(false)
      return
    }
    setShut(true)
    const timer = setTimeout(() => setClock(index), 580)
    return () => clearTimeout(timer)
  }, [index, clock])

  return (
    <>
      <Lid data-shut={isShut}>
        <Screen>
          <div aria-live="polite"><MenuBar app={t('win.sheet')} clock={times[clock]} /></div>
          <Bar><strong>{t('win.budget')}</strong></Bar>
          <Formula><span>F12</span>{format(1240)}</Formula>
          <Grid aria-label={t('win.budget')}>
            <thead>
              <tr><th />{'ABCDEFG'.split('').map(column => <th key={column}>{column}</th>)}</tr>
            </thead>
            <tbody>
              <tr>
                <th>1</th>
                {(['item', 'from', 'quote', 'paid', 'due', 'left'] as const).map(key => <th key={key}>{t(`win.${key}`)}</th>)}
                <th />
              </tr>
              {ITEMS.map(([item, source, quote, paid], i) => (
                <tr key={item}>
                  <th>{i + 2}</th>
                  <td>{t(`win.${item}`)}</td>
                  <td>{t(`win.${source}`)}</td>
                  <td>{quote !== undefined ? format(quote) : undefined}</td>
                  <td>{paid !== undefined ? format(paid) : undefined}</td>
                  <td>{quote !== paid ? t(item === 'plumber' ? 'win.today' : 'win.next') : undefined}</td>
                  <td data-active={item === 'plumber'}>
                    {item === 'plumber' ? <CaretText text={format(quote - paid)} /> : quote !== undefined ? format(quote - paid) : undefined}
                  </td>
                  <td />
                </tr>
              ))}
            </tbody>
          </Grid>
        </Screen>
      </Lid>
      <Base />
      <TimeSwitch label={t('windows-switchers.two.label')} times={times} index={index} onIndexChange={setIndex} />
    </>
  )
}

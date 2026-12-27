import { useEffect, useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'

//
// Constants.
//

// An illustration of the comparison, using source paths relative to os/elements/.
const ELEMENTS = [
  'kernel/linux.bst',
  'rouge/bootc.bst',
  'rouge/system.bst',
  'rouge/compositor.bst',
  'kit/launcher.bst',
  'apps/files.bst',
  'test/session.bst',
  'rouge/update.bst',
  'oci/filesystem.bst',
  'oci/image.bst',
]

//
// Style.
//

const Ledger = tiwi.div`
  av-ledger
`

const Row = tiwi.div`
  av-pair
`

const Again = tiwi(Button)`
  av-again
`

const Result = tiwi.p`
  av-verdict
`

//
// Component.
//

export const BuildLedger: FC = () => {
  const t = useTranslations()
  const [count, setCount] = useState(ELEMENTS.length)

  useEffect(() => {
    if (count < ELEMENTS.length) {
      const timer = setTimeout(() => setCount(count + 1), 90)
      return () => clearTimeout(timer)
    }
  }, [count])

  return (
    <Ledger>
      <Row>
        <strong>{t('dev.build')}</strong>
        <Again onClick={() => setCount(matchMedia('(prefers-reduced-motion: reduce)').matches ? ELEMENTS.length : 0)}>
          {t('dev.again')}
          <svg width="16" height="16" viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true">
            <path d="M3 3v5h5M3.4 8a7 7 0 1 1 .4 5" />
          </svg>
        </Again>
      </Row>
      {ELEMENTS.map((path, i) => (
        <Row key={path} data-matched={i < count}>
          <code>{path}</code>
          <svg width="14" height="14" viewBox="0 0 14 14" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true">
            <path d="m1.5 7 3.5 3.5 7-7" />
          </svg>
          <code aria-hidden="true">{path}</code>
        </Row>
      ))}
      <Result aria-live="polite">{count === ELEMENTS.length ? t('dev.result') : undefined}</Result>
    </Ledger>
  )
}

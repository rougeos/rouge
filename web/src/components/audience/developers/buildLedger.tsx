import { useEffect, useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'

//
// Constants.
//

// BuildStream cache key prefixes from verdicts.json in green main repro.yml
// run 51861419474 (nine elements) and the passing kernel job of run
// 51668423135 (kernel/linux.bst, logged in verdicts.json of run 51861419474).
// Paths are relative to os/elements/.
const ELEMENTS = [
  ['kernel/linux.bst', '833410bb376c'],
  ['rouge/compositor.bst', 'aec05c61abfa'],
  ['apps/files.bst', '767c8b34d505'],
  ['kit/launcher.bst', '3ee802aa3d67'],
  ['kit/painter.bst', '00220fcf3823'],
  ['rouge/accounts.bst', '24686dc34ffc'],
  ['rouge/bootc-config.bst', '5893b9e22f72'],
  ['rouge/hardening.bst', 'db458bf3f376'],
  ['rouge/initramfs.bst', '7f5c911c7679'],
  ['oci/image.bst', '7ea0fdc33115'],
] as const

//
// Style.
//

const Ledger = tiwi.div`
  av-ledger
`

const Row = tiwi.div`
  av-pair
`

const Hash = tiwi.code`
  av-hash
`

const Again = tiwi(Button)`
  av-again
`

const Match = tiwi.span`
  av-match
`

const Result = tiwi.p`
  av-verdict
`

//
// Component.
//

export const BuildLedger: FC = () => {
  const t = useTranslations()
  const [count, setCount] = useState<number>(ELEMENTS.length)

  useEffect(() => {
    if (count < ELEMENTS.length) {
      const timer = setTimeout(() => setCount(count + 1), 90)
      return () => clearTimeout(timer)
    }
  }, [count])

  return (
    <Ledger>
      <Row>
        <strong>{t('dev.element')}</strong>
        <strong>{t('dev.cacheKey')}</strong>
        <Again onClick={() => setCount(matchMedia('(prefers-reduced-motion: reduce)').matches ? ELEMENTS.length : 0)}>
          {t('dev.again')}
          <svg width="16" height="16" viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true">
            <path d="M3 3v5h5M3.4 8a7 7 0 1 1 .4 5" />
          </svg>
        </Again>
      </Row>
      {ELEMENTS.map(([path, hash], i) => (
        <Row key={path} data-matched={i < count}>
          <code>{path}</code>
          <Hash>{hash}</Hash>
          <Match aria-hidden={i >= count || undefined}>
            <svg width="14" height="14" viewBox="0 0 14 14" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true">
              <path d="m1.5 7 3.5 3.5 7-7" />
            </svg>
            {t('dev.identical')}
          </Match>
        </Row>
      ))}
      <Result aria-live="polite">{count === ELEMENTS.length ? t('dev.result') : undefined}</Result>
    </Ledger>
  )
}

import { useState } from 'react'
import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import { GuideIcon } from './guideIcon'

//
// Constants.
//

const TIMES = ['first', 'saved', 'changed', 'later', 'now'] as const
const LAST = TIMES.length - 1
const VERSIONS = ['draft', 'bridge', 'station', 'station'] as const

//
// Style.
//

const Timeline = tiwi.div`
  guide-stage
  guide-time
  px-4
  py-7
  sm:p-12
  lg:p-16
`

const Panel = tiwi.div`
  mx-auto
  max-w-[840px]
`

const FileView = tiwi.div`
  grid
  overflow-hidden
  rounded-window
  bg-surface-1
  shadow-[var(--guide-shadow)]
  md:grid-cols-[2fr_3fr]
`

const Folder = tiwi.div`
  space-y-1
  bg-fill-1
  p-3
  sm:p-6
`

const FolderName = tiwi.h3`
  mb-1
  sm:mb-3
  flex
  items-center
  justify-between
  gap-2
  px-2
  font-semibold
`

const Stamp = tiwi.span`
  guide-muted
  font-mono
  text-sm
  tabular-nums
`

const File = tiwi.div`
  flex
  items-center
  gap-2
  rounded-lg
  px-2
  py-1
  sm:py-2
  text-sm

  ${{
    current: `
      bg-accent-tint
      font-medium
    `,
  }}
`

const Inspector = tiwi.div`
  p-5
  sm:p-8
`

const Compare = tiwi.h4`
  guide-label
  guide-muted
  mb-4
`

const Changes = tiwi.div`
  min-h-28
  sm:min-h-24
  space-y-1
  font-mono
  text-sm
  leading-relaxed
`

const Line = tiwi.p`
  rounded-md
  px-2
  py-1
  ${{
    removed: `
      bg-danger/10
      line-through
    `,
    added: `
      bg-positive/10
      text-syntax-string
    `,
  }}
`

const Restore = tiwi.button`
  guide-action
  guide-primary
  mt-4
`

const Controls = tiwi.div`
  mx-auto
  mt-5
  max-w-[690px]
  sm:mt-9
`

const Scrubber = tiwi.div`
  relative
  mx-7
  flex
  h-11
  items-center
  justify-between
  before:absolute
  before:h-0.5
  before:w-full
  before:bg-line-2
`

const Tick = tiwi.span`
  relative
  h-4
  w-0.5
  bg-inverse
`

const Slider = tiwi.input`
  absolute
  -inset-x-3
  h-full
  w-[calc(100%+24px)]
  appearance-none
  bg-transparent
  guide-thumb
`

const Labels = tiwi.div`
  flex
  justify-between
`

const Time = tiwi.button`
  min-h-11
  w-14
  rounded-full
  font-mono
  text-xs
  tabular-nums
  aria-pressed:guide-primary
  sm:text-sm
`

const Hint = tiwi.p`
  mt-4
  text-center
  text-sm
  font-medium
  leading-relaxed
`

const Notes = tiwi.div`
  mt-9
  grid
  gap-7
  md:grid-cols-3
  lg:gap-16
`

const Subtitle = tiwi.h3`
  mb-2
  text-xl
  font-semibold
  tracking-tight
`

const Text = tiwi.p`
  guide-muted
  leading-relaxed
`

//
// Component.
//

export const SnapshotDemo: FC = () => {
  const t = useTranslations()
  const [index, setIndex] = useState(LAST)
  const [restored, setRestored] = useState<number>()
  const current = restored === undefined ? 'station' : VERSIONS[restored]
  const selected = VERSIONS[index] ?? current
  const hasChanges = selected !== current
  const time = t(`snapshot.${TIMES[index]}`)
  const isRestored = restored !== undefined && index === LAST

  return (
    <>
      <Timeline>
        <Panel>
          <FileView>
            <Folder>
              <FolderName>{t('snapshot.folder')}<Stamp>{time}</Stamp></FolderName>
              <File><GuideIcon name="photo" />{t('snapshot.photo')}</File>
              <File $current><GuideIcon name="file" />{t('snapshot.notes')}</File>
              <File><GuideIcon name="file" />{t('snapshot.map')}</File>
            </Folder>
            <Inspector>
              <Compare>{hasChanges ? t('snapshot.diff', { time }) : t('snapshot.content')}</Compare>
              <Changes>
                <Line>{t('snapshot.trail')}</Line>
                {hasChanges && <Line $removed>{t(`snapshot.${current}`)}</Line>}
                <Line $added={hasChanges}>{t(`snapshot.${selected}`)}</Line>
              </Changes>
              {isRestored ? (
                <Restore onClick={() => setRestored(undefined)}>{t('guide.reset')}</Restore>
              ) : (
                <Restore
                  disabled={!hasChanges}
                  onClick={() => {
                    setRestored(index)
                    setIndex(LAST)
                  }}
                >
                  <GuideIcon name="snapshots" size={18} />{t('snapshot.restore')}
                </Restore>
              )}
            </Inspector>
          </FileView>
          <Controls dir="ltr">
            <Scrubber>
              {TIMES.map(key => <Tick key={key} />)}
              <Slider
                type="range"
                min={0}
                max={LAST}
                step={1}
                value={index}
                aria-label={t('snapshot.time')}
                aria-valuetext={time}
                onChange={event => setIndex(event.target.valueAsNumber)}
              />
            </Scrubber>
            <Labels>
              {TIMES.map((key, i) => (
                <Time key={key} aria-pressed={i === index} onClick={() => setIndex(i)}>
                  {t(`snapshot.${key}`)}
                </Time>
              ))}
            </Labels>
          </Controls>
          <Hint role="status">
            {isRestored ? t('snapshot.restored', { time: t(`snapshot.${TIMES[restored]}`) }) :
              hasChanges ? t('snapshot.replace', { time }) : t('snapshot.same')}
          </Hint>
        </Panel>
      </Timeline>
      <Notes>
        {(['interval', 'history', 'backup'] as const).map(key => (
          <div key={key}>
            <Subtitle>{t(`snapshot.${key}`)}</Subtitle>
            <Text>{t(`snapshot.${key}.detail`)}</Text>
          </div>
        ))}
      </Notes>
    </>
  )
}

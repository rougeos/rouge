import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'

//
// Props.
//

interface PrintedDiagramProps {
  readonly kind: 'versions' | 'folders'
}

//
// Style.
//

const Print = tiwi.div`
  border-y
  border-line-1
  py-[3.5cqi]
  text-[clamp(.82rem,3.55cqi,1.75rem)]
`

const Root = tiwi.div`
  flex
  items-center
  gap-[3cqi]
  font-medium
`

const Tree = tiwi.dl`
  ms-[3.5cqi]
  border-s
  border-line-3
`

const Branch = tiwi.div`
  relative
  flex
  items-baseline
  gap-[3cqi]
  pt-[4cqi]
  ps-[7cqi]
  before:absolute
  before:start-0
  before:top-[calc(4cqi+.75em)]
  before:h-px
  before:w-[5cqi]
  before:bg-line-3
  last:after:absolute
  last:after:-start-px
  last:after:top-[calc(4cqi+.75em)]
  last:after:bottom-0
  last:after:w-px
  last:after:bg-[light-dark(#fcfbf9,#1a1a1d)]
`

const Folder = tiwi.dt`
  w-[8ch]
  shrink-0
  font-mono
  font-medium
`

const Versions = tiwi.div`
  relative
  flex
  justify-around
`

const Version = tiwi.div`
  flex
  w-1/2
  flex-col
  items-center
  gap-[2cqi]
  font-medium
`

const Return = tiwi.svg`
  absolute
  top-[5cqi]
  w-[19cqi]
  text-secondary
  rtl:-scale-x-100
`

const Icon = tiwi.svg`
  w-[21cqi]
  ${{
    accent: 'text-[color:var(--foil)]',
    folder: 'w-[7cqi]',
  }}
`

//
// Component.
//

export const PrintedDiagram: FC<PrintedDiagramProps> = props => {
  const { kind } = props
  const t = useTranslations()

  return (
    <Print>
      {kind === 'folders' ? (
        <>
          <Root>
            <Icon $accent $folder viewBox="0 0 32 28" stroke="currentColor" strokeWidth="1.6" fill="none" aria-hidden="true">
              <path d="M2 4h11l4 4h13v17H2ZM2 11h28" />
            </Icon>
            {t('guide.home.account')}
          </Root>
          <Tree>
            {(['user', 'apps', 'config'] as const).map(folder => (
              <Branch key={folder}>
                <Folder>{t(`guide.home.${folder}`)}</Folder>
                <dd>{t(`guide.home.${folder}Text`)}</dd>
              </Branch>
            ))}
          </Tree>
        </>
      ) : (
        <Versions>
          <Return viewBox="0 0 88 20" stroke="currentColor" fill="none" strokeWidth="1.6" aria-hidden="true">
            <path d="M2 10h83m-9-8 9 8-9 8" />
          </Return>
          {(['current', 'previous'] as const).map(version => (
            <Version key={version}>
              <Icon $accent={version === 'current'} viewBox="0 0 92 68" stroke="currentColor" fill="none" strokeWidth="1.55" aria-hidden="true">
                <path d="m3 24 43-21 43 21-43 21Zm0 10 43 21 43-21M3 44l43 21 43-21" />
              </Icon>
              {t(`guide.updates.${version}`)}
            </Version>
          ))}
        </Versions>
      )}
    </Print>
  )
}

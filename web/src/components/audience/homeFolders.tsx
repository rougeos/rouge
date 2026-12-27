import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import { AudienceIcon } from './audienceIcon'

//
// Constants.
//

const FOLDERS = [
  { path: '~/user', label: 'pc.folders.user', icon: 'account' },
  { path: '~/apps', label: 'pc.folders.apps', icon: 'windows' },
  { path: '~/config', label: 'pc.folders.config', icon: 'chip' },
] as const

//
// Props.
//

interface HomeFoldersProps {
  readonly showsPaths?: boolean
}

//
// Style.
//

const Folders = tiwi.ul`
  audience-folders
  grid
  size-full
  grid-cols-3
  items-center
  gap-[4cqw]
  px-[6cqw]
  ${{
    paths: `
      grid-cols-1
      content-center
      justify-items-start
      gap-5
      px-[20cqw]
    `,
  }}
`

const Folder = tiwi.li`
  flex
  flex-col
  items-center
  gap-4
  text-center
  text-[clamp(13px,3.5cqw,18px)]
  font-semibold
  ${{
    path: `
      flex-row
      gap-6
      font-mono
      text-[clamp(16px,5cqw,22px)]
      font-medium
    `,
  }}
`

const Tab = tiwi.div`
  audience-folder
  relative
  isolate
  grid
  aspect-[1.25]
  w-full
  place-items-center
  pt-[8%]
  ${{
    small: `
      w-[clamp(58px,17cqw,88px)]
      pt-2
    `,
  }}
`

//
// Component.
//

export const HomeFolders: FC<HomeFoldersProps> = props => {
  const { showsPaths } = props
  const t = useTranslations()

  return (
    <Folders $paths={showsPaths}>
      {FOLDERS.map(folder => (
        <Folder key={folder.path} $path={showsPaths}>
          <Tab $small={showsPaths}><AudienceIcon name={folder.icon} size={showsPaths ? 23 : 30} /></Tab>
          {showsPaths ? <bdi dir="ltr">{folder.path}</bdi> : t(folder.label)}
        </Folder>
      ))}
    </Folders>
  )
}

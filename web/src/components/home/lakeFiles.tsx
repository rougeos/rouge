import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'

//
// Constants.
//

const GRANDPA = 'Grandpa_laughing.jpg'

const PHOTOS = [
  ['IMG_0418_dock.jpg', '4.2', '8:04 AM'],
  ['IMG_0419_dock.jpg', '4.2', '8:04 AM'],
  ['Canoe_02.jpg', '3.6', '9:48 AM'],
  ['IMG_0451.jpg', '2.8', '10:32 AM'],
  ['Picnic_table.jpg', '3.1', '12:16 PM'],
  ['IMG_0468.jpg', '4.1', '2:08 PM'],
  ['Boat_house.jpg', '3.7', '4:15 PM'],
  [GRANDPA, '3.4', '5:36 PM'],
  ['Lake_sunset_01.jpg', '4.8', '7:34 PM'],
  ['Lake_sunset_02.jpg', '4.6', '7:36 PM'],
  ['IMG_0532.jpg', '3.9', '7:41 PM'],
  ['IMG_0533.jpg', '3.9', '7:41 PM'],
  ['Bonfire.jpg', '3.2', '8:12 PM'],
] as const

//
// Props.
//

interface LakeFilesProps {
  readonly count: number
  readonly isArchived: boolean
  readonly isSelected?: boolean
}

//
// Style.
//

const Window = tiwi.div`
  hv-window
  hv-browser
`

const Toolbar = tiwi.div`
  hv-titlebar
`

const Heading = tiwi.div`
  hv-folder-title
`

const Items = tiwi.span`
  hv-items
`

const Search = tiwi.span`
  hv-search
`

const SearchIcon = tiwi.svg`
  size-3.5
  shrink-0
`

const Sidebar = tiwi.div`
  hv-sidebar
`

const Place = tiwi.div`
  hv-place
`

const List = tiwi.div`
  hv-list
`

const Row = tiwi.div`
  hv-file
`

const Name = tiwi.span`
  hv-filename
`

const HeadingRow = tiwi.div`
  hv-file
  hv-file-head
`

const Icon = tiwi.svg`
  size-4
  shrink-0
`

//
// Component.
//

export const LakeFiles: FC<LakeFilesProps> = props => {
  const { count, isArchived, isSelected } = props
  const t = useTranslations()
  const groups = ([
    { name: 'archive', count: isArchived ? 8 : 7, threshold: 72 },
    { name: 'duplicates', count: 16, threshold: 74 },
    { name: 'sunsets', count: 24, threshold: 82 },
  ] as const).filter(group => count >= group.threshold)
  // Each group replaces its contents with one folder in the root.
  const itemCount = groups.reduce((total, group) => total - group.count + 1, 214)
  const photos = PHOTOS
    .filter(([name]) => count < 74 || (name !== 'IMG_0419_dock.jpg' && name !== 'IMG_0533.jpg'))
    .filter(([name]) => count < 82 || !name.startsWith('Lake_sunset'))
    .filter(([name]) => !isArchived || name !== GRANDPA)
    .sort(([first], [second]) => first.localeCompare(second, 'en'))

  return (
    <Window>
      <Toolbar>
        <Heading>
          {t('home.lake.folder')}
          <Items>{t('home.lake.count', { count: itemCount })}</Items>
        </Heading>
        <Search>
          <SearchIcon viewBox="0 0 14 14" fill="none" stroke="currentColor" strokeWidth="1.4" strokeLinecap="round" aria-hidden="true">
            <circle cx="6" cy="6" r="4.5" />
            <path d="m9.5 9.5 3 3" />
          </SearchIcon>
          {t('home.lake.search')}
        </Search>
      </Toolbar>
      <Sidebar>
        {t('home.lake.favorites')}
        {(['desktop', 'documents', 'downloads', 'pictures', 'folder'] as const).map(place => (
          <Place key={place}>{t(`home.lake.${place}`)}</Place>
        ))}
      </Sidebar>
      <List>
        <HeadingRow>
          <Name>{t('home.lake.name')}</Name>
          <span>{t('home.lake.size')}</span>
          <span>{t('home.lake.date')}</span>
        </HeadingRow>
        {groups.map(group => (
          <Row key={group.name} data-folder={group.name}>
            <Name>
              <Icon viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="1.3" strokeLinejoin="round" aria-hidden="true">
                <path d="M1.5 4A1.5 1.5 0 0 1 3 2.5h3l1.75 2H13A1.5 1.5 0 0 1 14.5 6v6a1.5 1.5 0 0 1-1.5 1.5H3A1.5 1.5 0 0 1 1.5 12Z" />
              </Icon>
              <strong>{t(`home.lake.${group.name}`)}</strong>
            </Name>
            <span>{t('home.lake.count', { count: group.count })}</span>
          </Row>
        ))}
        {photos.map(([name, size, time]) => (
          <Row
            key={name}
            data-selected={name === GRANDPA && isSelected}
            data-photo={name === GRANDPA || undefined}
          >
            <Name>
              <Icon viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="1.3" aria-hidden="true">
                <path d="M3 2h6l4 4v8H3ZM9 2v4h4M5 11l2-2 2 2 1-1 1 1" />
              </Icon>
              {name === GRANDPA ? t('home.lake.photo') : name}
            </Name>
            <span>{t('home.lake.fileSize', { size })}</span>
            <span>{time}</span>
          </Row>
        ))}
      </List>
    </Window>
  )
}

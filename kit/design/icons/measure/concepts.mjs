// The concepts compared, and which icon each set uses for them.
//
// Names are Iconify names (https://iconify.design), which keep each set's own file names with a
// suffix convention per set (see `sets` below). A concept maps to a base name, which the set's
// convention turns into an outline and a filled name, or to an explicit pair [outline, filled].
// `null` means the set has no icon for the concept; a filled name of `null` means no filled twin.

export const concepts = [
  'folder', 'folder-open', 'file', 'file-text', 'image', 'search', 'settings', 'close', 'check',
  'plus', 'minus', 'chevron-up', 'chevron-down', 'chevron-left', 'chevron-right', 'arrow-left',
  'arrow-right', 'more', 'trash', 'edit', 'copy', 'download', 'upload', 'share', 'link', 'star',
  'heart', 'bell', 'user', 'users', 'lock', 'home', 'calendar', 'clock', 'play', 'pause', 'mic',
  'send', 'chat', 'paperclip', 'sidebar', 'window', 'terminal', 'wifi', 'battery', 'volume', 'sun',
  'moon', 'eye', 'filter', 'refresh', 'info', 'warning',
];

// Concepts that are pure strokes (nothing to fill). A set that offers no filled twin for these
// is not penalised: the outline is shown in both columns, marked "same".
export const linear = new Set([
  'close', 'check', 'plus', 'minus', 'chevron-up', 'chevron-down', 'chevron-left', 'chevron-right',
  'arrow-left', 'arrow-right', 'more', 'link', 'refresh', 'download', 'upload', 'paperclip', 'wifi',
]);

const sfx = (o, f) => ({ o: (n) => n + o, f: f === null ? null : (n) => n + f });

const base = {
  lucide: {
    label: 'Lucide', prefix: 'lucide', ...sfx('', null),
    map: {
      folder: 'folder', 'folder-open': 'folder-open', file: 'file', 'file-text': 'file-text', image: 'image',
      search: 'search', settings: 'settings', close: 'x', check: 'check', plus: 'plus', minus: 'minus',
      'chevron-up': 'chevron-up', 'chevron-down': 'chevron-down', 'chevron-left': 'chevron-left', 'chevron-right': 'chevron-right',
      'arrow-left': 'arrow-left', 'arrow-right': 'arrow-right', more: 'ellipsis', trash: 'trash-2', edit: 'pencil',
      copy: 'copy', download: 'download', upload: 'upload', share: 'share', link: 'link', star: 'star', heart: 'heart',
      bell: 'bell', user: 'user', users: 'users', lock: 'lock', home: 'house', calendar: 'calendar', clock: 'clock',
      play: 'play', pause: 'pause', mic: 'mic', send: 'send', chat: 'message-circle', paperclip: 'paperclip',
      sidebar: 'panel-left', window: 'app-window', terminal: 'square-terminal', wifi: 'wifi', battery: 'battery-full',
      volume: 'volume-2', sun: 'sun', moon: 'moon', eye: 'eye', filter: 'funnel', refresh: 'refresh-cw', info: 'info',
      warning: 'triangle-alert',
    },
  },
  ph: {
    label: 'Phosphor', prefix: 'ph', ...sfx('', '-fill'),
    weights: { thin: '-thin', light: '-light', regular: '', bold: '-bold' },
    map: {
      folder: 'folder', 'folder-open': 'folder-open', file: 'file', 'file-text': 'file-text', image: 'image',
      search: 'magnifying-glass', settings: 'gear', close: 'x', check: 'check', plus: 'plus', minus: 'minus',
      'chevron-up': 'caret-up', 'chevron-down': 'caret-down', 'chevron-left': 'caret-left', 'chevron-right': 'caret-right',
      'arrow-left': 'arrow-left', 'arrow-right': 'arrow-right', more: 'dots-three', trash: 'trash', edit: 'pencil-simple',
      copy: 'copy', download: 'download-simple', upload: 'upload-simple', share: 'export', link: 'link', star: 'star',
      heart: 'heart', bell: 'bell', user: 'user', users: 'users', lock: 'lock', home: 'house', calendar: 'calendar-blank',
      clock: 'clock', play: 'play', pause: 'pause', mic: 'microphone', send: 'paper-plane-right', chat: 'chat-circle',
      paperclip: 'paperclip', sidebar: 'sidebar-simple', window: 'app-window', terminal: 'terminal-window', wifi: 'wifi-high',
      battery: 'battery-full', volume: 'speaker-high', sun: 'sun', moon: 'moon', eye: 'eye', filter: 'funnel',
      refresh: 'arrow-clockwise', info: 'info', warning: 'warning',
    },
  },
  tabler: {
    label: 'Tabler', prefix: 'tabler', ...sfx('', '-filled'),
    map: {
      folder: 'folder', 'folder-open': 'folder-open', file: 'file', 'file-text': 'file-text', image: 'photo',
      search: 'search', settings: 'settings', close: 'x', check: 'check', plus: 'plus', minus: 'minus',
      'chevron-up': 'chevron-up', 'chevron-down': 'chevron-down', 'chevron-left': 'chevron-left', 'chevron-right': 'chevron-right',
      'arrow-left': 'arrow-left', 'arrow-right': 'arrow-right', more: 'dots', trash: 'trash', edit: 'pencil',
      copy: 'copy', download: 'download', upload: 'upload', share: 'share-2', link: 'link', star: 'star', heart: 'heart',
      bell: 'bell', user: 'user', users: 'users', lock: 'lock', home: 'home', calendar: 'calendar', clock: 'clock',
      play: 'player-play', pause: 'player-pause', mic: 'microphone', send: 'send', chat: 'message-circle',
      paperclip: 'paperclip', sidebar: 'layout-sidebar', window: 'app-window', terminal: 'terminal-2', wifi: 'wifi',
      battery: 'battery-4', volume: 'volume', sun: 'sun', moon: 'moon', eye: 'eye', filter: 'filter', refresh: 'refresh',
      info: 'info-circle', warning: 'alert-triangle',
    },
  },
  'material-symbols': {
    label: 'Material Symbols', prefix: 'material-symbols', ...sfx('-outline', ''),
    alt: { light: 'material-symbols-light' },
    map: {
      folder: 'folder', 'folder-open': 'folder-open', file: 'draft', 'file-text': 'description', image: 'image',
      search: 'search', settings: 'settings', close: 'close', check: 'check', plus: 'add', minus: 'remove',
      'chevron-up': 'keyboard-arrow-up', 'chevron-down': 'keyboard-arrow-down', 'chevron-left': 'chevron-left', 'chevron-right': 'chevron-right',
      'arrow-left': 'arrow-back', 'arrow-right': 'arrow-forward', more: 'more-horiz', trash: 'delete', edit: 'edit',
      copy: 'content-copy', download: 'download', upload: 'upload', share: 'ios-share', link: 'link', star: 'star',
      heart: 'favorite', bell: 'notifications', user: 'person', users: 'group', lock: 'lock', home: 'home',
      calendar: 'calendar-today', clock: 'schedule', play: 'play-arrow', pause: 'pause', mic: 'mic', send: 'send',
      chat: 'chat-bubble', paperclip: 'attach-file', sidebar: 'side-navigation', window: 'web-asset', terminal: 'terminal',
      wifi: 'wifi', battery: 'battery-full-alt', volume: 'volume-up', sun: 'light-mode', moon: 'dark-mode', eye: 'visibility',
      filter: 'filter-alt', refresh: 'refresh', info: 'info', warning: 'warning',
    },
  },
  fluent: {
    label: 'Fluent', prefix: 'fluent', sized: [16, 20, 24],
    o: (n, s = 20) => `${n}-${s}-regular`, f: (n, s = 20) => `${n}-${s}-filled`,
    map: {
      folder: 'folder', 'folder-open': 'folder-open', file: 'document', 'file-text': 'document-text', image: 'image',
      search: 'search', settings: 'settings', close: 'dismiss', check: 'checkmark', plus: 'add', minus: 'subtract',
      'chevron-up': 'chevron-up', 'chevron-down': 'chevron-down', 'chevron-left': 'chevron-left', 'chevron-right': 'chevron-right',
      'arrow-left': 'arrow-left', 'arrow-right': 'arrow-right', more: 'more-horizontal', trash: 'delete', edit: 'edit',
      copy: 'copy', download: 'arrow-download', upload: 'arrow-upload', share: 'share-ios', link: 'link', star: 'star',
      heart: 'heart', bell: 'alert', user: 'person', users: 'people', lock: 'lock-closed', home: 'home',
      calendar: 'calendar-ltr', clock: 'clock', play: 'play', pause: 'pause', mic: 'mic', send: 'send', chat: 'chat',
      paperclip: 'attach', sidebar: 'panel-left', window: 'window', terminal: 'window-console', wifi: 'wifi-1',
      battery: 'battery-10', volume: 'speaker-2', sun: 'weather-sunny', moon: 'weather-moon', eye: 'eye', filter: 'filter',
      refresh: 'arrow-clockwise', info: 'info', warning: 'warning',
    },
  },
  heroicons: {
    label: 'Heroicons', prefix: 'heroicons', ...sfx('', '-solid'),
    map: {
      folder: 'folder', 'folder-open': 'folder-open', file: 'document', 'file-text': 'document-text', image: 'photo',
      search: 'magnifying-glass', settings: 'cog-6-tooth', close: 'x-mark', check: 'check', plus: 'plus', minus: 'minus',
      'chevron-up': 'chevron-up', 'chevron-down': 'chevron-down', 'chevron-left': 'chevron-left', 'chevron-right': 'chevron-right',
      'arrow-left': 'arrow-left', 'arrow-right': 'arrow-right', more: 'ellipsis-horizontal', trash: 'trash', edit: 'pencil',
      copy: 'document-duplicate', download: 'arrow-down-tray', upload: 'arrow-up-tray', share: 'arrow-up-on-square',
      link: 'link', star: 'star', heart: 'heart', bell: 'bell', user: 'user', users: 'users', lock: 'lock-closed',
      home: 'home', calendar: 'calendar', clock: 'clock', play: 'play', pause: 'pause', mic: 'microphone',
      send: 'paper-airplane', chat: 'chat-bubble-oval-left', paperclip: 'paper-clip', sidebar: null, window: 'window',
      terminal: 'command-line', wifi: 'wifi', battery: 'battery-100', volume: 'speaker-wave', sun: 'sun', moon: 'moon',
      eye: 'eye', filter: 'funnel', refresh: 'arrow-path', info: 'information-circle', warning: 'exclamation-triangle',
    },
  },
  ri: {
    label: 'Remix Icon', prefix: 'ri', ...sfx('-line', '-fill'),
    map: {
      folder: 'folder', 'folder-open': 'folder-open', file: 'file', 'file-text': 'file-text', image: 'image',
      search: 'search', settings: 'settings-3', close: 'close', check: 'check', plus: 'add', minus: 'subtract',
      'chevron-up': 'arrow-up-s', 'chevron-down': 'arrow-down-s', 'chevron-left': 'arrow-left-s', 'chevron-right': 'arrow-right-s',
      'arrow-left': 'arrow-left', 'arrow-right': 'arrow-right', more: 'more', trash: 'delete-bin', edit: 'pencil',
      copy: 'file-copy', download: 'download', upload: 'upload', share: 'share-box', link: ['link', null], star: 'star',
      heart: 'heart', bell: 'notification-3', user: 'user', users: 'group', lock: 'lock', home: 'home', calendar: 'calendar',
      clock: 'time', play: 'play', pause: 'pause', mic: 'mic', send: 'send-plane', chat: 'chat-3', paperclip: 'attachment',
      sidebar: 'side-bar', window: 'window', terminal: 'terminal-box', wifi: 'wifi', battery: 'battery', volume: 'volume-up',
      sun: 'sun', moon: 'moon', eye: 'eye', filter: 'filter', refresh: 'refresh', info: 'information', warning: 'alert',
    },
  },
  ion: {
    label: 'Ionicons', prefix: 'ion', ...sfx('-outline', ''),
    map: {
      folder: 'folder', 'folder-open': 'folder-open', file: 'document', 'file-text': 'document-text', image: 'image',
      search: 'search', settings: 'settings', close: 'close', check: 'checkmark', plus: 'add', minus: 'remove',
      'chevron-up': 'chevron-up', 'chevron-down': 'chevron-down', 'chevron-left': 'chevron-back', 'chevron-right': 'chevron-forward',
      'arrow-left': 'arrow-back', 'arrow-right': 'arrow-forward', more: 'ellipsis-horizontal', trash: 'trash', edit: 'pencil',
      copy: 'copy', download: 'download', upload: 'push', share: 'share', link: 'link', star: 'star', heart: 'heart',
      bell: 'notifications', user: 'person', users: 'people', lock: 'lock-closed', home: 'home', calendar: 'calendar',
      clock: 'time', play: 'play', pause: 'pause', mic: 'mic', send: 'send', chat: 'chatbubble', paperclip: 'attach',
      sidebar: null, window: 'browsers', terminal: 'terminal', wifi: 'wifi', battery: 'battery-full', volume: 'volume-high',
      sun: 'sunny', moon: 'moon', eye: 'eye', filter: 'funnel', refresh: 'refresh', info: 'information-circle',
      warning: 'warning',
    },
  },
  bi: {
    label: 'Bootstrap Icons', prefix: 'bi', ...sfx('', '-fill'),
    map: {
      folder: 'folder', 'folder-open': ['folder2-open', null], file: 'file-earmark', 'file-text': 'file-earmark-text',
      image: 'image', search: 'search', settings: 'gear', close: 'x', check: 'check', plus: 'plus', minus: 'dash',
      'chevron-up': 'chevron-up', 'chevron-down': 'chevron-down', 'chevron-left': 'chevron-left', 'chevron-right': 'chevron-right',
      'arrow-left': 'arrow-left', 'arrow-right': 'arrow-right', more: 'three-dots', trash: 'trash', edit: 'pencil',
      copy: 'copy', download: 'download', upload: 'upload', share: 'box-arrow-up', link: 'link-45deg', star: 'star',
      heart: 'heart', bell: 'bell', user: 'person', users: 'people', lock: 'lock', home: 'house', calendar: 'calendar',
      clock: 'clock', play: 'play', pause: 'pause', mic: 'mic', send: 'send', chat: 'chat', paperclip: 'paperclip',
      sidebar: 'layout-sidebar', window: 'window', terminal: 'terminal', wifi: 'wifi', battery: 'battery-full',
      volume: 'volume-up', sun: 'sun', moon: 'moon', eye: 'eye', filter: 'funnel', refresh: 'arrow-clockwise',
      info: 'info-circle', warning: 'exclamation-triangle',
    },
  },
  iconoir: {
    label: 'Iconoir', prefix: 'iconoir', ...sfx('', '-solid'),
    map: {
      folder: 'folder', 'folder-open': null, file: 'empty-page', 'file-text': 'page', image: 'media-image',
      search: 'search', settings: 'settings', close: 'xmark', check: 'check', plus: 'plus', minus: 'minus',
      'chevron-up': 'nav-arrow-up', 'chevron-down': 'nav-arrow-down', 'chevron-left': 'nav-arrow-left', 'chevron-right': 'nav-arrow-right',
      'arrow-left': 'arrow-left', 'arrow-right': 'arrow-right', more: 'more-horiz', trash: 'trash', edit: 'edit-pencil',
      copy: 'copy', download: 'download', upload: 'upload', share: 'share-ios', link: 'link', star: 'star', heart: 'heart',
      bell: 'bell', user: 'user', users: 'group', lock: 'lock', home: 'home', calendar: 'calendar', clock: 'clock',
      play: 'play', pause: 'pause', mic: 'microphone', send: 'send', chat: 'chat-bubble', paperclip: 'attachment',
      sidebar: 'sidebar-collapse', window: 'app-window', terminal: 'terminal', wifi: 'wifi', battery: 'battery-full',
      volume: 'sound-high', sun: 'sun-light', moon: 'half-moon', eye: 'eye', filter: 'filter', refresh: 'refresh',
      info: 'info-circle', warning: 'warning-triangle',
    },
  },
  solar: {
    label: 'Solar', prefix: 'solar', ...sfx('-linear', '-bold'),
    map: {
      folder: 'folder', 'folder-open': 'folder-open', file: 'file', 'file-text': 'file-text', image: 'gallery',
      search: 'magnifer', settings: 'settings', close: 'close', check: 'check', plus: 'add', minus: 'minus',
      'chevron-up': 'alt-arrow-up', 'chevron-down': 'alt-arrow-down', 'chevron-left': 'alt-arrow-left', 'chevron-right': 'alt-arrow-right',
      'arrow-left': 'arrow-left', 'arrow-right': 'arrow-right', more: 'menu-dots', trash: 'trash-bin-minimalistic', edit: 'pen',
      copy: 'copy', download: 'download-minimalistic', upload: 'upload-minimalistic', share: 'share', link: 'link',
      star: 'star', heart: 'heart', bell: 'bell', user: 'user', users: 'users-group-rounded', lock: 'lock', home: 'home',
      calendar: 'calendar', clock: 'clock-circle', play: 'play', pause: 'pause', mic: 'microphone', send: 'plain',
      chat: 'chat-round', paperclip: 'paperclip', sidebar: 'sidebar-minimalistic', window: 'window-frame',
      terminal: 'code-square', wifi: 'wi-fi', battery: 'battery-full', volume: 'volume-loud',
      sun: 'sun', moon: 'moon', eye: 'eye', filter: 'filter', refresh: 'refresh', info: 'info-circle',
      warning: 'danger-triangle',
    },
  },
  carbon: {
    label: 'Carbon', prefix: 'carbon', ...sfx('', '-filled'),
    map: {
      folder: 'folder', 'folder-open': 'folder-open', file: 'document-blank', 'file-text': 'document', image: 'image',
      search: 'search', settings: 'settings', close: 'close', check: 'checkmark', plus: 'add', minus: 'subtract',
      'chevron-up': 'chevron-up', 'chevron-down': 'chevron-down', 'chevron-left': 'chevron-left', 'chevron-right': 'chevron-right',
      'arrow-left': 'arrow-left', 'arrow-right': 'arrow-right', more: 'overflow-menu-horizontal', trash: 'trash-can',
      edit: 'edit', copy: 'copy', download: 'download', upload: 'upload', share: 'share', link: 'link', star: 'star',
      heart: 'favorite', bell: 'notification', user: 'user', users: 'user-multiple', lock: 'locked', home: 'home',
      calendar: 'calendar', clock: 'time', play: 'play', pause: 'pause', mic: 'microphone', send: 'send', chat: 'chat',
      paperclip: 'attachment', sidebar: 'open-panel-left', window: 'application-web', terminal: 'terminal', wifi: 'wifi',
      battery: 'battery-full', volume: 'volume-up', sun: 'light', moon: 'asleep', eye: 'view', filter: 'filter',
      refresh: 'renew', info: 'information', warning: 'warning-alt',
    },
  },
  hugeicons: {
    label: 'Hugeicons (free)', prefix: 'hugeicons', ...sfx('', null),
    map: {
      folder: 'folder-01', 'folder-open': 'folder-open', file: 'file-01', 'file-text': 'file-02', image: 'image-01',
      search: 'search-01', settings: 'settings-01', close: 'cancel-01', check: 'tick-02', plus: 'add-01', minus: 'minus-sign',
      'chevron-up': 'arrow-up-01', 'chevron-down': 'arrow-down-01', 'chevron-left': 'arrow-left-01', 'chevron-right': 'arrow-right-01',
      'arrow-left': 'arrow-left-02', 'arrow-right': 'arrow-right-02', more: 'more-horizontal', trash: 'delete-02',
      edit: 'pencil-edit-01', copy: 'copy-01', download: 'download-01', upload: 'upload-01', share: 'share-05', link: 'link-01',
      star: 'star', heart: 'favourite', bell: 'notification-01', user: 'user', users: 'user-group', lock: 'square-lock-02',
      home: 'home-01', calendar: 'calendar-01', clock: 'clock-01', play: 'play', pause: 'pause', mic: 'mic-01', send: 'sent',
      chat: 'bubble-chat', paperclip: 'attachment-01', sidebar: 'sidebar-left', window: 'browser', terminal: 'computer-terminal-01',
      wifi: 'wifi-01', battery: 'battery-full', volume: 'volume-high', sun: 'sun-01', moon: 'moon-02', eye: 'view',
      filter: 'filter', refresh: 'refresh', info: 'information-circle', warning: 'alert-02',
    },
  },
  mingcute: {
    label: 'MingCute', prefix: 'mingcute', ...sfx('-line', '-fill'),
    map: {
      folder: 'folder', 'folder-open': 'folder-open', file: 'file', 'file-text': 'document', image: 'pic',
      search: 'search', settings: 'settings-3', close: 'close', check: 'check', plus: 'add', minus: 'minimize',
      'chevron-up': 'up', 'chevron-down': 'down', 'chevron-left': 'left', 'chevron-right': 'right',
      'arrow-left': 'arrow-left', 'arrow-right': 'arrow-right', more: 'more-1', trash: 'delete-2', edit: 'pencil',
      copy: 'copy-2', download: 'download-2', upload: 'upload-2', share: 'share-forward', link: 'link', star: 'star',
      heart: 'heart', bell: 'notification', user: 'user-3', users: 'group', lock: 'lock', home: 'home-4', calendar: 'calendar',
      clock: 'time', play: 'play', pause: 'pause', mic: 'mic', send: 'send-plane', chat: 'chat-1', paperclip: 'attachment',
      sidebar: 'sidebar-left', window: 'web', terminal: 'terminal-box', wifi: 'wifi', battery: 'battery',
      volume: 'volume', sun: 'sun', moon: 'moon', eye: 'eye-2', filter: 'filter', refresh: 'refresh-2', info: 'information',
      warning: 'alert',
    },
  },
};

// Our own sets, built by ../lucide-filled/build.mjs: Lucide with filled twins we drew, the same
// with a few optical corrections, and Tabler completed with twins we drew where it has none.
// They come first on the page.
const ours = {
  'lucide-ours': { label: 'Lucide + our fills', prefix: 'lucide-ours', local: true, ...sfx('', '-filled'), map: base.lucide.map },
  'lucide-adj': { label: 'Lucide, adjusted + our fills', prefix: 'lucide-adj', local: true, ...sfx('', '-filled'), map: base.lucide.map },
  'tabler-ours': { label: 'Tabler + our 3 fills', prefix: 'tabler-ours', local: true, ...sfx('', '-filled'), map: base.tabler.map },
};
export const sets = { ...ours, ...base };

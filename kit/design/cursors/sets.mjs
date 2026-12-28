// The cursor sets the comparison page shows, each pinned to one archive by its SHA-256.
// `members` is what is taken out of the archive and `cursors` the folder of Xcursor files in it.
// Facts, sources and what each lacks are in ../cursors.md. `group` places a set on the page: the
// first round's shortlist, the sets added in the second round, and imitations of Apple's design.
// `format` says how a set publishes its cursors: Xcursor files (the default), KDE's SVG format
// ("scalable"), or SVG sources with a build config ("capitaine", "xcursorgen"), which the script
// renders with resvg the way the set's own build would.
export const SETS = [
  {
    id: "adwaita", group: "shortlist", short: "Adwaita", name: "Adwaita", version: "51.0 (last Xcursor release)", maker: "GNOME (drawn by Jakub Steiner)",
    licence: "LGPL-3.0 or CC-BY-SA-3.0", licenceUrl: "https://gitlab.gnome.org/GNOME/adwaita-icon-theme/-/blob/51.0/COPYING",
    flag: "copyleft / share-alike",
    home: "https://gitlab.gnome.org/GNOME/adwaita-icon-theme",
    url: "https://download.gnome.org/sources/adwaita-icon-theme/51/adwaita-icon-theme-51.0.tar.xz",
    sha256: "ba561cf3c96305a47179fa5605856ad695c9238ea07f7093aebd9ba80c4e323b",
    members: ["adwaita-icon-theme-51.0/Adwaita/cursors"], cursors: "adwaita-icon-theme-51.0/Adwaita/cursors",
  },
  {
    id: "breeze", group: "shortlist", short: "Breeze", name: "Breeze", version: "Plasma 6.8.4", maker: "KDE (drawn by Ken Vermette)",
    licence: "GPL-2.0 (cursor folder's COPYING; see the note)", licenceUrl: "https://invent.kde.org/plasma/breeze/-/blob/master/cursors/Breeze/COPYING",
    flag: "copyleft",
    home: "https://invent.kde.org/plasma/breeze/-/tree/master/cursors",
    url: "https://download.kde.org/stable/plasma/6.8.4/breeze-6.8.4.tar.xz",
    sha256: "ebda867fc134719273291839ae05ea1e678989b5c822d724549d59612be907c5",
    members: ["breeze-6.8.4/cursors/Breeze/Breeze/cursors"], cursors: "breeze-6.8.4/cursors/Breeze/Breeze/cursors",
  },
  {
    id: "bibata", group: "shortlist", short: "Bibata", name: "Bibata Modern Classic", version: "2.0.7", maker: "Abdulkaiz Khatri (ful1e5)",
    licence: "GPL-3.0", licenceUrl: "https://github.com/ful1e5/Bibata_Cursor/blob/main/LICENSE",
    flag: "copyleft",
    home: "https://github.com/ful1e5/Bibata_Cursor",
    url: "https://github.com/ful1e5/Bibata_Cursor/releases/download/v2.0.7/Bibata-Modern-Classic.tar.xz",
    sha256: "7d3495864e5bbef02f5e77de760b2905903b63c71495a78ef6306d19a3b556d8",
    cursors: "Bibata-Modern-Classic/cursors",
  },
  {
    id: "phinger", group: "shortlist", short: "Phinger", name: "Phinger (dark)", version: "2.2", maker: "Philipp Schaffrath",
    licence: "CC-BY-SA-4.0", licenceUrl: "https://github.com/phisch/phinger-cursors/blob/master/LICENSE",
    flag: "share-alike",
    home: "https://github.com/phisch/phinger-cursors",
    url: "https://github.com/phisch/phinger-cursors/releases/download/v2.2/phinger-cursors-variants.tar.bz2",
    sha256: "46d4cfc30a38c19cada3339027b5a78f7b0bf74f3220eba7001c4fdd9d5a6e56",
    members: ["./phinger-cursors-dark/cursors"], cursors: "phinger-cursors-dark/cursors",
  },
  {
    id: "hackneyed", group: "shortlist", short: "Hackneyed", name: "Hackneyed", version: "0.9.3", maker: "Richard Ferreira",
    licence: "MIT", licenceUrl: "https://gitlab.com/Enthymeme/hackneyed-x11-cursors/-/blob/master/LICENSE",
    home: "https://gitlab.com/Enthymeme/hackneyed-x11-cursors",
    url: "https://gitlab.com/-/project/6703061/uploads/1947bc32837caa903cfabf16c80971d7/Hackneyed-0.9.3-right-handed.tar.bz2",
    sha256: "9944266274c64767b9a5e2f4df548a7509e90fd7c92e4cc0e6077d8403516cda",
    cursors: "Hackneyed/cursors",
  },
  {
    id: "apple", group: "imitation", short: "apple_ cursor", name: "apple_cursor “macOS”", version: "2.0.1", maker: "Abdulkaiz Khatri (ful1e5)",
    licence: "GPL-3.0", licenceUrl: "https://github.com/ful1e5/apple_cursor/blob/main/LICENSE",
    flag: "copyleft; imitates Apple's design",
    home: "https://github.com/ful1e5/apple_cursor",
    url: "https://github.com/ful1e5/apple_cursor/releases/download/v2.0.1/macOS.tar.xz",
    sha256: "9c6e5e13b068ce51a9e90a9abd6ce232ec7d25d4ceb05aa8ac76efbb99c76762",
    members: ["./macOS/cursors"], cursors: "macOS/cursors",
  },
  {
    id: "yaru", group: "added", short: "Yaru", name: "Yaru", version: "27.04.0", maker: "Ubuntu (Canonical and community)",
    licence: "CC-BY-SA-4.0", licenceUrl: "https://github.com/ubuntu/yaru/blob/master/LICENSE_CCBYSA",
    flag: "share-alike",
    home: "https://github.com/ubuntu/yaru",
    url: "https://github.com/ubuntu/yaru/archive/refs/tags/27.04.0.tar.gz",
    sha256: "81001ff7dd1e6cd992f3b5db393e56993377d852e95d3538660ddeedd430a58a",
    members: ["yaru-27.04.0/icons/Yaru/cursors"], cursors: "yaru-27.04.0/icons/Yaru/cursors",
  },
  {
    id: "posy", group: "added", short: "Posy", name: "Posy's cursor (Linux port)", version: "1.6", maker: "Michiel de Boer (design); port by simtrami",
    licence: "CC-BY-NC-4.0", licenceUrl: "https://github.com/simtrami/posy-improved-cursor-linux/blob/main/LICENSE",
    flag: "non-commercial",
    home: "https://github.com/simtrami/posy-improved-cursor-linux",
    url: "https://github.com/simtrami/posy-improved-cursor-linux/archive/refs/tags/1.6.tar.gz",
    sha256: "4bc7c3bc7448035568364b68ce95ee612889d57542b649ef7131eba851d326ea",
    members: ["posy-improved-cursor-linux-1.6/Posy_Cursor/cursors"], cursors: "posy-improved-cursor-linux-1.6/Posy_Cursor/cursors",
  },
  // Added in the second round (2026-12-17).
  {
    id: "pop", group: "added", short: "Pop", name: "Pop", version: "3.5.1", maker: "System76",
    licence: "CC-BY-SA-4.0", licenceUrl: "https://github.com/pop-os/icon-theme/blob/master/LICENSE",
    flag: "share-alike",
    home: "https://github.com/pop-os/icon-theme",
    url: "https://github.com/pop-os/icon-theme/archive/refs/tags/v3.5.1.tar.gz",
    sha256: "92e73f252e5e9c8a1124623a7d421410ef43c798a4a992955e6eb4f666f5c8a0",
    members: ["icon-theme-3.5.1/Pop/cursors"], cursors: "icon-theme-3.5.1/Pop/cursors",
  },
  {
    id: "elementary", group: "added", short: "elementary", name: "elementary", version: "9.0.0 (its SVG cursors, rendered)", maker: "elementary",
    licence: "GPL-3.0", licenceUrl: "https://github.com/elementary/icons/blob/main/COPYING",
    flag: "copyleft",
    home: "https://github.com/elementary/icons/tree/main/cursors",
    url: "https://github.com/elementary/icons/archive/refs/tags/9.0.0.tar.gz",
    sha256: "c8b43a6208145b87355c5d5d3e8b72e35bd1337e8bf76739c6a6e1a691de2b9c",
    members: ["icons-9.0.0/cursors/cursors_scalable"], cursors: "icons-9.0.0/cursors/cursors_scalable", format: "scalable",
  },
  {
    id: "fluent", group: "added", short: "Fluent", name: "Fluent cursors", version: "2026-07-27", maker: "Vince Liuice",
    licence: "GPL-3.0", licenceUrl: "https://github.com/vinceliuice/Fluent-icon-theme/blob/master/cursors/LICENSE",
    flag: "copyleft",
    home: "https://github.com/vinceliuice/Fluent-icon-theme/tree/master/cursors",
    url: "https://github.com/vinceliuice/Fluent-icon-theme/archive/refs/tags/2026-07-27.tar.gz",
    sha256: "24a8aca29a5b652a0e60ff8e5f12b86fe4b9c4c969565fad7c3fa7c1742b3631",
    members: ["Fluent-icon-theme-2026-07-27/cursors/dist/cursors"], cursors: "Fluent-icon-theme-2026-07-27/cursors/dist/cursors",
  },
  {
    id: "breezex", group: "added", short: "BreezeX", name: "BreezeX Black", version: "2.0.1", maker: "Abdulkaiz Khatri (ful1e5)",
    licence: "GPL-3.0", licenceUrl: "https://github.com/ful1e5/BreezeX_Cursor/blob/main/LICENSE",
    flag: "copyleft",
    home: "https://github.com/ful1e5/BreezeX_Cursor",
    url: "https://github.com/ful1e5/BreezeX_Cursor/releases/download/v2.0.1/BreezeX-Black.tar.xz",
    sha256: "773b75523748173409ee622841b0f74b1e80617a5c5b3dcbb53a7ac3d06cc233",
    cursors: "BreezeX-Black/cursors",
  },
  {
    id: "vimix", group: "added", short: "Vimix", name: "Vimix", version: "2020-02-24", maker: "Vince Liuice",
    licence: "GPL-3.0", licenceUrl: "https://github.com/vinceliuice/Vimix-cursors/blob/master/LICENSE",
    flag: "copyleft",
    home: "https://github.com/vinceliuice/Vimix-cursors",
    url: "https://github.com/vinceliuice/Vimix-cursors/archive/refs/tags/2020-02-24.tar.gz",
    sha256: "69298d02264b5b15239c340f8fa899f91574c0eac49ad5745e8e588315423618",
    members: ["Vimix-cursors-2020-02-24/dist/cursors"], cursors: "Vimix-cursors-2020-02-24/dist/cursors",
  },
  {
    id: "googledot", group: "added", short: "Google Dot", name: "Google Dot Black", version: "2.0.0", maker: "Abdulkaiz Khatri (ful1e5)",
    licence: "GPL-3.0", licenceUrl: "https://github.com/ful1e5/Google_Cursor/blob/main/LICENSE",
    flag: "copyleft",
    home: "https://github.com/ful1e5/Google_Cursor",
    url: "https://github.com/ful1e5/Google_Cursor/releases/download/v2.0.0/GoogleDot-Black.tar.gz",
    sha256: "f9d84dccabfac08626a1a48cdbc4af909154988f3d66d39013a844fcafbd00e3",
    cursors: "GoogleDot-Black/cursors",
  },
  {
    id: "volantes", group: "added", short: "Volantes", name: "Volantes", version: "b13a4bb (2022; its SVGs, rendered)", maker: "varlesh",
    licence: "GPL-2.0", licenceUrl: "https://github.com/varlesh/volantes-cursors/blob/master/LICENSE",
    flag: "copyleft",
    home: "https://github.com/varlesh/volantes-cursors",
    url: "https://github.com/varlesh/volantes-cursors/archive/b13a4bbf6bd1d7e85fadf7f2ecc44acc198f8d01.tar.gz",
    sha256: "24a8b82fb99011032669c8721e11ddb05350b57baff7f2b3751853b6868acce1",
    members: ["volantes-cursors-b13a4bbf6bd1d7e85fadf7f2ecc44acc198f8d01/src"], cursors: "volantes-cursors-b13a4bbf6bd1d7e85fadf7f2ecc44acc198f8d01",
    format: "xcursorgen", configDir: "src/config", svgDir: "src/volantes_cursors",
  },
  // Imitations of Apple's design, besides apple_cursor above.
  {
    id: "capitaine", group: "imitation", short: "capitaine", name: "capitaine-cursors (dark)", version: "r4 (its SVGs, rendered)", maker: "Keefer Rourke",
    licence: "LGPL-3.0-or-later", licenceUrl: "https://github.com/keeferrourke/capitaine-cursors/blob/master/COPYING",
    flag: "weak copyleft; inspired by macOS",
    home: "https://github.com/keeferrourke/capitaine-cursors",
    url: "https://github.com/keeferrourke/capitaine-cursors/archive/refs/tags/r4.tar.gz",
    sha256: "41f66e9f4d41729dc5e9185aab3bc4a719fdcca939e6f3f590b6b811b28dedd2",
    members: ["capitaine-cursors-r4/src"], cursors: "capitaine-cursors-r4", format: "capitaine", svgDir: "src/svg/dark",
  },
  {
    id: "whitesur", group: "imitation", short: "WhiteSur", name: "WhiteSur cursors", version: "e190baf (2025-04)", maker: "Vince Liuice",
    licence: "GPL-3.0", licenceUrl: "https://github.com/vinceliuice/WhiteSur-cursors/blob/master/LICENSE",
    flag: "copyleft; imitates Apple's design",
    home: "https://github.com/vinceliuice/WhiteSur-cursors",
    url: "https://github.com/vinceliuice/WhiteSur-cursors/archive/e190baf618ed95ee217d2fd45589bd309b37672b.tar.gz",
    sha256: "35c817c2c26bc4d2c06801cfe6c924a068ad771d3846c5203b04d1c893dd5664",
    members: ["WhiteSur-cursors-e190baf618ed95ee217d2fd45589bd309b37672b/dist/cursors"], cursors: "WhiteSur-cursors-e190baf618ed95ee217d2fd45589bd309b37672b/dist/cursors",
  },
  {
    id: "mcmojave", group: "imitation", short: "McMojave", name: "McMojave cursors", version: "7d0bfc1 (2021-02)", maker: "Vince Liuice",
    licence: "GPL-3.0", licenceUrl: "https://github.com/vinceliuice/McMojave-cursors/blob/master/LICENSE",
    flag: "copyleft; imitates Apple's design",
    home: "https://github.com/vinceliuice/McMojave-cursors",
    url: "https://github.com/vinceliuice/McMojave-cursors/archive/7d0bfc1f91028191cdc220b87fd335a235ee4439.tar.gz",
    sha256: "66150af26f6f6257c4b9160b47cb9569020482ef55ea05b819b14f0663621702",
    members: ["McMojave-cursors-7d0bfc1f91028191cdc220b87fd335a235ee4439/dist/cursors"], cursors: "McMojave-cursors-7d0bfc1f91028191cdc220b87fd335a235ee4439/dist/cursors",
  },
  // Our own set (T101), one direction. Kinds drawn by hand are SVG files in ours/drawn/
  // (<kind>.svg, viewBox 0 0 24 24 or larger, the hot spot in data-hot="x y"); the other kinds come from
  // ours/generated/, drawn by ours/draw.mjs in KDE's SVG format. The busy cursors take the
  // theme's accent; `accentDemos` shows two more.
  {
    id: "ours", group: "ours", short: "Ours", name: "Ours (draft)", version: "draft",
    maker: "drawn for this review", licence: "MIT", format: "scalable", local: "ours/generated", drawn: "ours/drawn",
    accent: "theme", accentDemos: ["#2f7cf6", "#e5484d"],
    // Kinds that show another kind's drawing on our desktop.
    near: { "all-scroll": "move", "all-resize": "move" },
    // A very subtle shadow under every kind: 1 pt down, a 1.5 pt blur, black at 22%. It is a
    // parameter of the set, not part of any drawing (see withShadow in fetch.mjs).
    shadow: { dy: 1, blur: 1.5, alpha: 0.22 },
  },
];

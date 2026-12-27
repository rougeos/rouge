import type { FC } from 'react'
import tiwi from 'tiwi'

//
// Constants.
//

// Fixed positions keep the same shoreline across server render and hydration.
const PINES = [
  [28, 443, 2], [91, 425, 1.25], [134, 422, 1.6], [184, 413, .7], [222, 421, .55],
  [1191, 384, 1.9], [1150, 366, 1.2], [1122, 379, 1.4], [1084, 390, .95],
  [1062, 401, .7], [1022, 409, .89], [995, 421, .5], [976, 424, .45],
]

//
// Style.
//

const Sun = tiwi.g`
  audience-sun
`

const Landscape = tiwi.svg`
  absolute
  inset-0
  -z-10
  size-full
`

//
// Component.
//

export const LakeScene: FC = () => {
  return (
    <Landscape aria-hidden="true" viewBox="0 0 1200 540" preserveAspectRatio="xMaxYMid slice">
      <defs>
        <linearGradient id="sky" x2="0" y2="1">
          <stop stopColor="var(--sky)" />
          <stop offset=".48" stopColor="var(--horizon)" />
          <stop offset=".78" stopColor="light-dark(#ffbf74,#e59981)" />
        </linearGradient>
        <radialGradient id="shine">
          <stop stopColor="light-dark(#fff9c0,#ffeeca)" />
          <stop offset="1" stopColor="light-dark(#ffe4a1,#97cfff)" stopOpacity="0" />
        </radialGradient>
        <linearGradient id="lake" x2="0" y2="1">
          <stop stopColor="light-dark(#ffde93,#ffcb90)" />
          <stop offset=".35" stopColor="light-dark(#75c6b8,#486e98)" />
          <stop offset="1" stopColor="light-dark(#007e89,#122c53)" />
        </linearGradient>
        <linearGradient id="shore" x2=".3" y2="1">
          <stop stopColor="light-dark(#13848a,#273e67)" />
          <stop offset="1" stopColor="light-dark(#073646,#0e1a35)" />
        </linearGradient>
        <pattern id="stars" width="193" height="126" patternUnits="userSpaceOnUse">
          <path d="M14 34h1m67 30h1m68-48h1m-21 73h2M44 108h1M6 75h.5" stroke="#fff" strokeWidth="1.5" strokeLinecap="round" />
        </pattern>
        <g id="pine">
          <path d="M0-114l-8 30 4-2-10 22 5-2-12 25 9-3-15 24 9-1-14 19 27-3L0-2l28 1-13-20 10 2-15-28 10 6-13-26 6 3-9-22 4 2Z" />
          <path d="M-2 4 0-93 2 4Z" />
        </g>
      </defs>
      <rect width="1200" height="540" fill="url(#sky)" />
      <rect width="1200" height="278" fill="url(#stars)" opacity="0.65" />
      <g transform="translate(986 151)">
        <Sun>
          <circle r="269" fill="url(#shine)" />
          <circle r="65" fill="#fffbda" />
        </Sun>
      </g>
      <path fill="#fff" opacity=".4" d="M462 125q52 0 130-9t110 2q138 5 112 7Zm509 62q43-2 67-8t88 1l74-1v8ZM0 220v-11q130-8 202-3t171 12Z" />
      <path d="M761 104q8-2 15 6 4-10 14-12m10 37q6-1 10 4 2-6 9-8m24-38q5 0 9 4 3-6 10-8" stroke="light-dark(#306078,#ebf0ff)" strokeWidth="2" fill="none" strokeLinecap="round" />
      <path fill="light-dark(#e9b07d,#807398)" d="M0 279 175 118 302 207 338 191 535 288 607 253 646 261 716 224 750 229 816 189 874 220 891 214 1004 258 1200 182V430H0Z" />
      <path fill="light-dark(#fae6be,#b7a3b9)" d="m716 224 34 5 66-40 58 31-47-13-15 17-12-8-40 24ZM175 118l127 89-66-16-38-32-55 31-61 14Z" />
      <path fill="light-dark(#a6b8a2,#555885)" d="M0 123 208 234 284 191 540 317 709 233 868 296 926 273 999 281 1064 240 1108 229 1200 152V400H0Z" />
      <path fill="light-dark(#66a69b,#3a507b)" d="M0 195Q85 194 192 259T368 304Q461 273 560 299T720 320Q861 296 930 311L1200 205V396H0Z" />
      <path fill="url(#shore)" d="M0 191Q147 245 219 305T523 343L717 364H0ZM1200 232Q1137 241 1072 282T822 359H1200Z" />
      <rect y="358" width="1200" height="182" fill="url(#lake)" />
      <path d="M1200 359H821L1089 445 1200 440ZM0 359H717L412 428 0 479Z" fill="url(#shore)" opacity=".36" />
      <g fill="#ffefba">
        {Array.from({ length: 21 }, (_, i) => (
          <rect key={i} x={780 - (i * 23) % 51} y={360 + i * 4.3} width={25 + (i * 31) % 68} height="1.6" rx="1" opacity={1 - i / 23} />
        ))}
      </g>
      <path d="M255 390h212m-39 14h66m14-15h110m-17 48h64m-222 28h230m45 28h82m11-24h140m-131-55h92m-62-23h98" stroke="#fffcdf" opacity=".55" />
      <path d="M1200 300Q1140 345 1100 352T1025 377Q960 397 921 405L1200 405Z" fill="url(#shore)" />
      <path d="M1200 333Q1081 366 1045 389T835 464Q999 458 1200 493ZM0 358Q212 408 269 404T518 456H0Z" fill="light-dark(#155561,#132646)" />
      <g fill="light-dark(#0c4048,#0c1831)">
        {PINES.map(([x, y, scale]) => <use key={x} href="#pine" transform={`translate(${x} ${y}) scale(${scale})`} />)}
        <path d="M1200 340Q1118 367 1050 392T849 467Q1049 451 1200 510ZM0 376Q180 410 252 412L376 450H0Z" />
      </g>
      <g fill="light-dark(#062e38,#080f20)">
        <use href="#pine" transform="translate(1170 506) scale(2.4)" />
        <use href="#pine" transform="translate(1108 520) scale(1.4)" />
        <use href="#pine" transform="translate(1048 528)" />
        <path d="M1200 430 902 540H1200ZM0 388Q132 424 292 454L593 540H0Z" />
      </g>
    </Landscape>
  )
}

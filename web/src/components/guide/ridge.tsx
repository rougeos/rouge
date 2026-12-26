import { useId } from 'react'
import type { FC } from 'react'
import tiwi from 'tiwi'

//
// Constants.
//

// A contour print. Each bank covers the lines of the one behind it.
const BANKS = [
  'M-20 358Q115 292 251 284T430 237Q508 203 562 220T690 207Q820 152 980 149',
  'M-20 402Q138 325 278 304C402 286 425 308 544 268S653 228 731 211S866 163 980 196',
  'M-20 426C157 337 285 374 412 324S532 258 614 247C720 233 757 314 980 220',
  'M-20 482Q84 382 280 366C456 352 513 415 760 274Q839 226 980 239',
  'M-20 492Q144 476 302 395C424 333 505 325 618 361S865 427 980 241',
  'M-20 492C242 395 393 496 559 433S853 309 980 323',
] as const

//
// Style.
//

const Print = tiwi.svg`
  block
  size-full
`

//
// Component.
//

export const Ridge: FC = () => {
  const id = useId()

  return (
    <Print aria-hidden="true" viewBox="0 0 960 480" preserveAspectRatio="xMidYMid slice">
      <defs>
        <linearGradient id={id} x2="0" y2="1">
          <stop stopColor="#ffdd75" />
          <stop offset="1" stopColor="#ff9200" />
        </linearGradient>
        <pattern id={id + 'lines'} width="4" height="4" patternUnits="userSpaceOnUse">
          <path d="M0 1h4" stroke="#fff1b4" strokeOpacity=".36" />
        </pattern>
        {BANKS.map((path, i) => <path key={path} id={id + i} d={path} />)}
      </defs>
      <g fill="none" stroke="currentColor" strokeWidth=".8" opacity=".38">
        <circle cx="613" cy="187" r="132" strokeDasharray="1 5" strokeWidth="5" />
        <circle cx="613" cy="187" r="141" />
        <circle cx="613" cy="187" r="187" strokeDasharray="3 6" />
        <path d="M613 11v75M390 187h95m253 0h180M613 314v38M420 88h14m-7-7v14m431-41h14m-7-7v14" />
      </g>
      <circle cx="613" cy="187" r="98" fill={`url(#${id})`} />
      <circle cx="613" cy="187" r="98" fill={`url(#${id}lines)`} />
      {BANKS.map((path, i) => (
        <g key={path} fill={`var(--ridge-${i})`}>
          <path d={path + 'V540H-20Z'} />
          <g fill="none" stroke="var(--ridge-ink)" strokeWidth=".85">
            {Array.from({ length: 24 }, (_, j) => (
              <use
                key={j}
                href={`#${id}${i}`}
                y={j * (4 + j / 8)}
                strokeOpacity={0.65 - j * 0.023}
              />
            ))}
          </g>
        </g>
      ))}
    </Print>
  )
}

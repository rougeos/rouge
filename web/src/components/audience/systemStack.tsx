import type { FC } from 'react'
import tiwi from 'tiwi'

//
// Constants.
//

// Each plate is drawn about its own origin, from the base up.
const PLATES = [422, 330, 238, 146]
const TOP = 'M-203 -10 -20 -101 Q0 -111 20 -101 L203 -10 Q223 0 203 10 L20 101 Q0 111 -20 101 L-203 10 Q-223 0 -203 -10Z'
const CIRCUIT = 'M0 -85v14l22 11v14m12-24v14l-5 3v10M50-62v10l-6 3v14M66-54v9l-4 2v15M84-44v14l-6 3v7M100-37v12l-6 3v9M115-29v9l-5 3v8M129-22v9l-5 3v6M145-14v8l-5 3v4'

//
// Props.
//

interface SystemStackProps {
  readonly index: number
}

//
// Style.
//

const Diagram = tiwi.svg`
  w-full
  overflow-visible
`

const Plate = tiwi.g`
  audience-plate
  ${{
    active: `audience-plate-lit`,
  }}
`

//
// Component.
//

export const SystemStack: FC<SystemStackProps> = props => {
  const { index } = props

  return (
    <Diagram aria-hidden="true" viewBox="0 0 620 590" fill="none">
      <defs>
        <linearGradient id="wafer" x2=".7" y2="1">
          <stop stopColor="light-dark(#fff,#52555a)" />
          <stop offset=".55" stopColor="light-dark(#f5f5f3,#282c31)" />
          <stop offset="1" stopColor="light-dark(#c2c7cd,#131519)" />
        </linearGradient>
        <linearGradient id="wafer-edge">
          <stop stopColor="#9fa4ab" />
          <stop offset=".06" stopColor="#d3d6d9" />
          <stop offset=".42" stopColor="#8b9098" />
          <stop offset=".49" stopColor="#e4e6e8" />
          <stop offset=".55" stopColor="#555961" />
          <stop offset=".95" stopColor="#91979f" />
          <stop offset="1" stopColor="#c8ced2" />
        </linearGradient>
        <linearGradient id="gold" x2=".7" y2="1">
          <stop stopColor="#fff5ac" />
          <stop offset=".5" stopColor="#ffd440" />
          <stop offset="1" stopColor="#ff9800" />
        </linearGradient>
        <linearGradient id="gold-edge">
          <stop stopColor="#ffc11c" />
          <stop offset=".22" stopColor="#ffe887" />
          <stop offset=".46" stopColor="#f08000" />
          <stop offset=".5" stopColor="#ffdb72" />
          <stop offset=".55" stopColor="#ac4500" />
          <stop offset="1" stopColor="#ffac20" />
        </linearGradient>
        <radialGradient id="stack-shadow">
          <stop stopColor="currentColor" stopOpacity=".28" />
          <stop offset="1" stopColor="currentColor" stopOpacity="0" />
        </radialGradient>
        <pattern id="pins" width="6" height="6" patternUnits="userSpaceOnUse">
          <circle cx="3" cy="3" r=".85" fill="currentColor" />
        </pattern>
        <g id="trace" strokeWidth="1.2">
          <path d={CIRCUIT} />
          <path d="M-4-85h8m27 15h6m10 8h6m10 8h6m12 10h6m10 7h6m9 8h6m8 7h6m10 8h6" strokeWidth="3" />
        </g>
      </defs>

      <g transform="translate(280 0)" stroke="currentColor" strokeOpacity=".22">
        <path d="M-267 14v24m-12-12h24M284 14v24m-12-12h24M-267 552v24m-12-12h24M284 552v24m-12-12h24" />
        <path d="M-241 26h505M-241 564h505M-267 48v496M284 48v496" strokeDasharray="1 5" />
        <path d="M-215 97v390m430-390v390M0 4v582M-257 116l492 246M-257 464 235 218" strokeDasharray="5 6" />
        <ellipse cx="0" cy="484" rx="251" ry="100" fill="url(#stack-shadow)" stroke="none" />
        <path d={TOP} transform="translate(0 457)" strokeDasharray="5 4" />
      </g>

      {PLATES.map((height, position) => {
        const isActive = index === position

        return (
          <Plate key={height} transform={`translate(280 ${height})`} $active={isActive}>
            <g stroke="var(--rim)" strokeLinejoin="round">
              <path d="M-213 0v18q0 5 10 10l183 91q20 10 40 0l183-91q10-5 10-10V0" fill="var(--edge)" />
              <path d="M-213 10q0 5 10 10l183 91q20 10 40 0l183-91q10-5 10-10" strokeOpacity=".5" />
              <path d={TOP} fill="var(--plane)" fillOpacity={isActive ? 1 : 0.93} />
              <path d={TOP} transform="scale(.967)" stroke="white" strokeOpacity=".65" />
              <path d={TOP} transform="scale(.82)" fill="url(#pins)" opacity=".34" />
              <path d="M-174 2h-9m366 0h-9M0-93v6m0 174v6" strokeWidth="2.5" />
              <use href="#trace" />
              <use href="#trace" transform="scale(-1 1)" />
              <use href="#trace" transform="scale(1 -1)" />
              <use href="#trace" transform="scale(-1 -1)" />
              <path d={TOP} transform="scale(.41)" fill="var(--plane)" />
              <path d={TOP} transform="translate(0 -4) scale(.4)" fill="var(--plane)" />
            </g>
            <g stroke="var(--etch)" strokeWidth="4" strokeLinejoin="round" strokeLinecap="round">
              {position === 0 && <path d="m-34-12 16 8-16 8M-9 8h28" />}
              {position === 1 && <path d="M0-28 36-11 0 6-36-11 0-28ZM-36-11V4L0 21 36 4v-15M0 6v15" />}
              {position === 2 && <path d="M-33-12a35 18 0 1 1 0 16m0-25v12h20M0-17v13l16 7" />}
              {position === 3 && <path d="M0-30q15 11 35 13 0 24-35 35-35-11-35-35 20-2 35-13Zm-14 24 10 6 18-12" />}
            </g>
            <g stroke="currentColor" strokeWidth={isActive ? 2 : 1}>
              <path d="M192-9l45-23h32" />
              <circle cx="192" cy="-9" r="4" fill={isActive ? '#ffbc15' : 'currentColor'} />
            </g>
            <text x="278" y="-26" fill="currentColor" fontFamily="var(--font-mono)" fontSize="18" fontWeight="550">
              {String(position + 1).padStart(2, '0')}
            </text>
          </Plate>
        )
      })}
    </Diagram>
  )
}

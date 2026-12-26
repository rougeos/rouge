import type { FC } from 'react'
import tiwi from 'tiwi'

//
// Props.
//

interface RfdPlateProps {
  readonly isCompact?: boolean
}

//
// Style.
//

const Drawing = tiwi.svg`
  pointer-events-none
  overflow-visible
  w-full
  max-w-[310px]
  mx-auto
  md:max-w-none
  select-none
  text-[color:var(--rfd-pen)]

  ${{
    compact: `
      hidden
      lg:block
    `,
  }}
`

//
// Component.
//

// Each sheet uses the same oblique projection. The registration lines run
// through all three sets of corners, including the marks on the cover.
export const RfdPlate: FC<RfdPlateProps> = props => {
  const { isCompact } = props

  return (
    <Drawing $compact={isCompact} viewBox="-300 -198 600 396" fill="none" aria-hidden="true">
      <defs>
        <linearGradient id="rfd-cover" x1="0" y1="0" x2="1" y2="1">
          <stop stopColor="#fff3bf" />
          <stop offset=".48" stopColor="#ffcf58" />
          <stop offset="1" stopColor="#ff9b17" />
        </linearGradient>
        <linearGradient id="rfd-middle" x1="0" y1="0" x2="1" y2=".7">
          <stop stopColor="#ffc740" />
          <stop offset="1" stopColor="#cd5302" />
        </linearGradient>
        <linearGradient id="rfd-base" x1="0" y1="0" x2="1" y2="1">
          <stop stopColor="#c46311" />
          <stop offset="1" stopColor="#52230c" />
        </linearGradient>
        <pattern id="rfd-hatch" patternUnits="userSpaceOnUse" width="5" height="5">
          <path d="M0 0V5" stroke="#fff1be" strokeWidth="1.5" />
        </pattern>
        <pattern id="rfd-mesh" patternUnits="userSpaceOnUse" width="20" height="20">
          <path d="M0 20V0H20" stroke="#7f3b00" strokeWidth="1.2" />
        </pattern>
        <rect id="rfd-sheet" x="-100" y="-100" width="200" height="200" rx="5" />
        <path id="rfd-cross" d="M-7 0H7M0-7V7" />
        <path id="rfd-edge" d="M-194 0 0 97 194 0v5L0 102-194 5Z" />
      </defs>

      <g stroke="currentColor" strokeWidth=".85">
        <g opacity=".48">
          <path d="M-285-25 85 160M-85 160 285-25M-285 25 85-160M-85-160 285 25" />
          <path d="M-245-70H245M-245 70H245M0-220V213" strokeDasharray="5 5" />
          <path d="M-200-210V210M200-210V210M-82-170H82M-82 170H82" />
          <circle r="218" strokeDasharray="3 7" />
          <circle r="233" strokeDasharray="1 6.32" strokeWidth="6" />
        </g>
        <use href="#rfd-cross" x="-200" y="-140" />
        <use href="#rfd-cross" x="200" y="-140" />
        <use href="#rfd-cross" x="-200" y="140" />
        <use href="#rfd-cross" x="200" y="140" />
        <path d="M-194-70V75M194-70V75" strokeDasharray="3 4" />
        <path d="M-264-70V70M-270-70h20M-270 0h20M-270 70h20M-268-66l8-8m-8 78 8-8m-8 78 8-8" />
        <path d="M-264-70V70" strokeDasharray="1 6" strokeWidth="7" />
      </g>

      <g transform="translate(0 70)">
        <use href="#rfd-edge" fill="#4c220c" />
        <g transform="matrix(1 .5 -1 .5 0 0)">
          <use href="#rfd-sheet" fill="url(#rfd-base)" stroke="#ffb63b" />
          <use href="#rfd-sheet" fill="url(#rfd-hatch)" opacity=".65" />
        </g>
      </g>
      <use href="#rfd-edge" fill="#aa4505" />
      <g transform="matrix(1 .5 -1 .5 0 0)">
        <use href="#rfd-sheet" fill="url(#rfd-middle)" stroke="#ffce65" />
        <use href="#rfd-sheet" fill="url(#rfd-hatch)" opacity=".85" transform="rotate(90)" />
        <rect x="-88" y="-88" width="176" height="176" rx="3" stroke="#ffe0a0" />
      </g>
      <g transform="translate(0 -70)">
        <use href="#rfd-edge" fill="#e67a0b" />
        <g transform="matrix(1 .5 -1 .5 0 0)">
          <use href="#rfd-sheet" fill="url(#rfd-cover)" stroke="#ffe49b" />
          <use href="#rfd-sheet" fill="url(#rfd-mesh)" opacity=".33" />
          <g stroke="#8b4000" strokeWidth=".8">
            <circle r="79" />
            <circle r="73" strokeWidth="5" strokeDasharray=".9 3.68" />
            <circle r="62" strokeDasharray="3 3" />
            <path d="M-100 0H100M0-100V100M-84-84 84 84M-84 84 84-84" />
            <use href="#rfd-cross" x="-84" y="-84" />
            <use href="#rfd-cross" x="84" y="-84" />
            <use href="#rfd-cross" x="-84" y="84" />
            <use href="#rfd-cross" x="84" y="84" />
            <circle r="53" fill="#ffb215" />
          </g>
          <circle r="53" fill="url(#rfd-hatch)" transform="rotate(45)" />
          <circle r="26" fill="#fff0ac" stroke="#944604" />
          <circle r="14" fill="#7c3406" />
        </g>
      </g>

      <g stroke="currentColor" strokeWidth="1">
        <path d="M0 27V174" strokeDasharray="3 4" />
        {[-70, 0, 70].map(y => (
          <g key={y} transform={`translate(0 ${y})`}>
            <circle cy="28" r="3" fill="#fff0b8" stroke="#974706" />
            <path d="M180 10h51l24-24h44" />
            <circle cx="180" cy="10" r="3" fill="#ffcb57" />
            <circle cx="299" cy="-14" r="2" fill="currentColor" />
          </g>
        ))}
      </g>
    </Drawing>
  )
}

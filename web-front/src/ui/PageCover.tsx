import type { ReactNode } from 'react'

// the dark band at the top of a page, with the hexagons of the game's map.
// The content of the page starts over its bottom edge: see the -mt-16 in the pages
function PageCover({ children }: { children?: ReactNode }) {
  return (
    <div className="relative bg-linear-to-r from-slate-900 to-slate-700 px-4 pt-8 pb-24 text-white">
      <svg aria-hidden="true" className="absolute inset-0 size-full text-white/10">
        {/* one tile of the drawing, repeated by the browser to fill the band */}
        <pattern id="hexagons" width="56" height="97" patternUnits="userSpaceOnUse">
          <path
            d="M28 0V16L0 32V65L28 81L56 65V32L28 16M28 81V97"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.5"
          />
        </pattern>
        <rect width="100%" height="100%" fill="url(#hexagons)" />
      </svg>
      {/* relative: above the drawing */}
      <div className="relative mx-auto max-w-5xl">{children}</div>
    </div>
  )
}

export default PageCover

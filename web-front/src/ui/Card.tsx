import type { ReactNode } from 'react'

type CardProps = {
  title?: string
  // at the end of the title line
  aside?: ReactNode
  children: ReactNode
}

// a white block on the grey background of a page
function Card({ title, aside, children }: CardProps) {
  return (
    <section className="min-w-0 rounded-xl bg-white p-5 text-slate-900 shadow-sm ring-1 ring-slate-200">
      {title && (
        <div className="mb-4 flex flex-wrap items-center justify-between gap-2">
          <h2 className="text-lg font-semibold">{title}</h2>
          {aside}
        </div>
      )}
      {children}
    </section>
  )
}

export default Card

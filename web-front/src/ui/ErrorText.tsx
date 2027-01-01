import type { ReactNode } from 'react'

type ErrorTextProps = {
  // lets an input point to its error (aria-describedby)
  id?: string
  children: ReactNode
}

// role="alert": screen readers read the message as soon as it appears
function ErrorText({ id, children }: ErrorTextProps) {
  return (
    <p id={id} role="alert" className="mt-1 text-sm text-red-600">
      {children}
    </p>
  )
}

export default ErrorText

import type { ComponentProps } from 'react'

// every prop of a <button>, except className: the style lives here
type ButtonProps = Omit<ComponentProps<'button'>, 'className'>

function Button({ type = 'button', ...props }: ButtonProps) {
  return (
    <button
      type={type}
      className="w-full rounded bg-slate-900 px-4 py-2 font-medium text-white hover:bg-slate-700 disabled:opacity-50"
      {...props}
    />
  )
}

export default Button

import type { ComponentProps } from 'react'

// every prop of a <button>, except className: the style lives here
type ButtonProps = Omit<ComponentProps<'button'>, 'className'> & {
  // primary: the wide dark button of a form, light: a small white one on a dark page,
  // accent: the main action of a page, in the orange of the game's buttons
  variant?: 'primary' | 'light' | 'accent'
}

const styles = {
  primary: 'w-full rounded bg-slate-900 px-4 py-2 font-medium text-white hover:bg-slate-700 disabled:opacity-50',
  light: 'rounded bg-white px-3 py-1 text-slate-900 hover:bg-slate-200 disabled:opacity-50',
  accent: 'rounded-lg bg-orange-700 px-4 py-2 font-medium text-white hover:bg-orange-800 disabled:opacity-50',
}

function Button({ type = 'button', variant = 'primary', ...props }: ButtonProps) {
  return <button type={type} className={styles[variant]} {...props} />
}

export default Button

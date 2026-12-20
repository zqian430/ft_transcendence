import { useId, type ComponentProps } from 'react'

// every prop of an <input>, except className, plus a label, a hint and an error message
type TextFieldProps = Omit<ComponentProps<'input'>, 'className'> & {
  label: string
  // the rules of the field, shown under it while there is no error
  hint?: string
  error?: string
}

function TextField({ label, hint, error, ...props }: TextFieldProps) {
  // a unique id, so the label and the messages point to this input
  const id = useId()
  const errorId = `${id}-error`
  const hintId = `${id}-hint`

  return (
    <div>
      <label htmlFor={id} className="mb-1 block text-sm font-medium">
        {label}
      </label>
      <input
        id={id}
        aria-invalid={error ? true : undefined}
        aria-describedby={error ? errorId : hint ? hintId : undefined}
        className={`w-full rounded border px-3 py-2 ${error ? 'border-red-600' : 'border-slate-300'}`}
        {...props}
      />
      {error && (
        <p id={errorId} className="mt-1 text-sm text-red-600">
          {error}
        </p>
      )}
      {!error && hint && (
        <p id={hintId} className="mt-1 text-sm text-slate-500">
          {hint}
        </p>
      )}
    </div>
  )
}

export default TextField

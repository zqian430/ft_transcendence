import { useState, type FormEvent } from 'react'
import { postJson, type ApiError } from '../api.ts'
import Button from '../ui/Button.tsx'
import ErrorText from '../ui/ErrorText.tsx'
import TextField from '../ui/TextField.tsx'
import type { AuthFormProps } from './AuthModal.tsx'

function RegisterForm({ email, onEmailChange, onRegistered }: AuthFormProps & { onRegistered: () => void }) {
  const [error, setError] = useState<ApiError | null>(null)
  const [sending, setSending] = useState(false)

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    // we send the form ourselves, the page must not reload
    event.preventDefault()
    // kept in a variable: event.currentTarget is empty after an await
    const formElement = event.currentTarget
    const form = new FormData(formElement)

    // the old error is about the previous try
    setError(null)
    setSending(true)
    // creates the account and sends the verification email: the player is not logged in
    const newError = await postJson('/api/auth/register', {
      username: form.get('username'),
      email,
      password: form.get('password'),
    })
    setSending(false)

    if (!newError) return onRegistered()
    setError(newError)
    // puts the cursor in the field to correct
    if (newError.field) formElement.querySelector<HTMLInputElement>(`[name="${newError.field}"]`)?.focus()
  }

  // the message to show under this field, if the error is about it
  function errorOf(field: string): string | undefined {
    return error?.field === field ? error.message : undefined
  }

  return (
    <form className="flex flex-col gap-4" onSubmit={handleSubmit}>
      {/* same rules as admin-server: the browser checks them before sending */}
      <TextField
        label="Username"
        name="username"
        autoComplete="username"
        required
        pattern="[A-Za-z0-9_\-]{3,20}"
        hint="3 to 20 characters: letters, digits, _ or -"
        error={errorOf('username')}
      />
      <TextField
        label="Email"
        type="email"
        name="email"
        autoComplete="email"
        required
        maxLength={254}
        value={email}
        onChange={(event) => onEmailChange(event.target.value)}
        error={errorOf('email')}
      />
      <TextField
        label="Password"
        type="password"
        name="password"
        autoComplete="new-password"
        required
        minLength={8}
        maxLength={128}
        hint="8 to 128 characters"
        error={errorOf('password')}
      />
      {/* the error is not about one field: shown for the whole form */}
      {error && !error.field && <ErrorText>{error.message}</ErrorText>}
      <Button type="submit" disabled={sending}>
        {sending ? 'Creating the account...' : 'Create the account'}
      </Button>
    </form>
  )
}

export default RegisterForm

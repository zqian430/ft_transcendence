import { useState, type FormEvent } from 'react'
import { postJson, type ApiError } from '../api.ts'
import Button from '../ui/Button.tsx'
import ErrorText from '../ui/ErrorText.tsx'
import TextField from '../ui/TextField.tsx'
import type { AuthFormProps } from './AuthModal.tsx'
import ResendVerification from './ResendVerification.tsx'

function LoginForm({ email, onEmailChange, onLoggedIn }: AuthFormProps & { onLoggedIn: () => void }) {
  const [error, setError] = useState<ApiError | null>(null)
  const [sending, setSending] = useState(false)

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    // we send the form ourselves, the page must not reload
    event.preventDefault()
    const form = new FormData(event.currentTarget)

    // the old error is about the previous try
    setError(null)
    setSending(true)
    const newError = await postJson('/api/auth/login', {
      email,
      password: form.get('password'),
    })
    setSending(false)

    if (newError) setError(newError)
    else onLoggedIn()
  }

  return (
    <form className="flex flex-col gap-4" onSubmit={handleSubmit}>
      {/* same limits as admin-server: the browser checks them before sending */}
      <TextField
        label="Email"
        type="email"
        name="email"
        autoComplete="email"
        required
        maxLength={254}
        value={email}
        onChange={(event) => onEmailChange(event.target.value)}
      />
      <TextField
        label="Password"
        type="password"
        name="password"
        autoComplete="current-password"
        required
        maxLength={128}
      />
      {/* never under a field: the server does not say if the email or the password is wrong */}
      {error && <ErrorText>{error.message}</ErrorText>}
      {error?.code === 'email_not_verified' && <ResendVerification key={email} email={email} />}
      <Button type="submit" disabled={sending}>
        {sending ? 'Logging in...' : 'Log in'}
      </Button>
    </form>
  )
}

export default LoginForm

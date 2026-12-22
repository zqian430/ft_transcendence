import { useState, type FormEvent } from 'react'
import { postJson } from '../api.ts'
import Button from '../ui/Button.tsx'
import TextField from '../ui/TextField.tsx'

function LoginForm({ onLoggedIn }: { onLoggedIn: () => void }) {
  const [error, setError] = useState('')
  const [sending, setSending] = useState(false)

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    // we send the form ourselves, the page must not reload
    event.preventDefault()
    const form = new FormData(event.currentTarget)

    setSending(true)
    const message = await postJson('/api/auth/login', {
      email: form.get('email'),
      password: form.get('password'),
    })
    setSending(false)

    if (message) setError(message)
    else onLoggedIn()
  }

  return (
    <form className="flex flex-col gap-4" onSubmit={handleSubmit}>
      {/* same limits as admin-server: the browser checks them before sending */}
      <TextField label="Email" type="email" name="email" autoComplete="email" required maxLength={254} />
      <TextField
        label="Password"
        type="password"
        name="password"
        autoComplete="current-password"
        required
        maxLength={128}
      />
      {error && (
        <p role="alert" className="text-sm text-red-600">
          {error}
        </p>
      )}
      <Button type="submit" disabled={sending}>
        {sending ? 'Logging in...' : 'Log in'}
      </Button>
    </form>
  )
}

export default LoginForm

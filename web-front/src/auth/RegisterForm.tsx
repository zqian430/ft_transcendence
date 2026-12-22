import { useState, type FormEvent } from 'react'
import { postJson } from '../api.ts'
import Button from '../ui/Button.tsx'
import TextField from '../ui/TextField.tsx'

function RegisterForm({ onLoggedIn }: { onLoggedIn: () => void }) {
  const [error, setError] = useState('')
  const [sending, setSending] = useState(false)

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    // we send the form ourselves, the page must not reload
    event.preventDefault()
    const form = new FormData(event.currentTarget)
    const email = form.get('email')
    const password = form.get('password')

    setSending(true)
    // register creates the account but does not log in: we log in right after
    const message =
      (await postJson('/api/auth/register', { username: form.get('username'), email, password })) ??
      (await postJson('/api/auth/login', { email, password }))
    setSending(false)

    if (message) setError(message)
    else onLoggedIn()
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
      />
      <TextField label="Email" type="email" name="email" autoComplete="email" required maxLength={254} />
      <TextField
        label="Password"
        type="password"
        name="password"
        autoComplete="new-password"
        required
        minLength={8}
        maxLength={128}
        hint="8 to 128 characters"
      />
      {error && (
        <p role="alert" className="text-sm text-red-600">
          {error}
        </p>
      )}
      <Button type="submit" disabled={sending}>
        {sending ? 'Creating the account...' : 'Create the account'}
      </Button>
    </form>
  )
}

export default RegisterForm

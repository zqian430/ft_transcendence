import { useEffect, useState, type FormEvent } from 'react'
import { useLocation } from 'react-router'
import { postJson, type ApiError } from '../api.ts'
import ForgotPasswordForm from '../auth/ForgotPasswordForm.tsx'
import Button from '../ui/Button.tsx'
import ErrorText from '../ui/ErrorText.tsx'
import TextField from '../ui/TextField.tsx'

type ResetPasswordProps = {
  // the reset logs out every browser of the account, maybe this one too
  onSessionChange: () => void
}

// the page /reset-password#token=...: opened from the link of the email
function ResetPassword({ onSessionChange }: ResetPasswordProps) {
  const { hash } = useLocation()
  const token = new URLSearchParams(hash.slice(1)).get('token') ?? ''

  return (
    <main className="mx-auto max-w-sm p-4">
      <h1 className="mb-4 text-xl font-semibold">Choose a new password</h1>
      {/* key: another link opened in this tab starts again from zero */}
      <NewPassword key={token} token={token} onSessionChange={onSessionChange} />
      <a href="/" className="mt-6 block text-sm underline">
        Back to the game
      </a>
    </main>
  )
}

function NewPassword({ token, onSessionChange }: ResetPasswordProps & { token: string }) {
  const [error, setError] = useState<ApiError | null>(null)
  const [sending, setSending] = useState(false)
  const [done, setDone] = useState(false)
  const [checking, setChecking] = useState(token !== '')
  // only used to ask for a new link
  const [email, setEmail] = useState('')

  // says at once that a link is dead, before the player types a password.
  // Another problem (server unavailable): the form is shown, it has its own errors
  useEffect(() => {
    if (!token) return
    postJson('/api/auth/check-reset-link', { token }).then((newError) => {
      if (newError?.code === 'invalid_link') setError(newError)
      setChecking(false)
    })
  }, [token])

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const form = new FormData(event.currentTarget)

    setError(null)
    setSending(true)
    // only now is the link used: opening the page only checks it
    const newError = await postJson('/api/auth/reset-password', {
      token,
      password: form.get('password'),
    })
    setSending(false)

    if (newError) return setError(newError)
    setDone(true)
    onSessionChange()
  }

  if (done) return <p role="status">Your password has been changed. You can now log in with it.</p>

  if (checking) return <p role="status">Checking the link...</p>

  // no token in the URL, or the server refused it
  if (!token || error?.code === 'invalid_link') {
    return (
      <>
        <div className="mb-4">
          <ErrorText>This link is not valid: it has expired or was already used. Ask for a new one.</ErrorText>
        </div>
        <ForgotPasswordForm email={email} onEmailChange={setEmail} />
      </>
    )
  }

  return (
    <form className="flex flex-col gap-4" onSubmit={handleSubmit}>
      {/* same rules as register */}
      <TextField
        label="New password"
        type="password"
        name="password"
        autoComplete="new-password"
        required
        minLength={8}
        maxLength={128}
        hint="8 to 128 characters"
        error={error?.field === 'password' ? error.message : undefined}
      />
      {error && !error.field && <ErrorText>{error.message}</ErrorText>}
      <Button type="submit" disabled={sending}>
        {sending ? 'Changing the password...' : 'Change the password'}
      </Button>
    </form>
  )
}

export default ResetPassword

import { useEffect, useRef, useState } from 'react'
import { useLocation } from 'react-router'
import { postJson, type ApiError } from '../api.ts'
import ResendVerification from '../auth/ResendVerification.tsx'
import type { Session } from '../auth/useSession.ts'
import Button from '../ui/Button.tsx'
import ErrorText from '../ui/ErrorText.tsx'
import TextField from '../ui/TextField.tsx'

type VerifyEmailProps = {
  session: Session
  // the link also logs in: the cookie is set
  onLoggedIn: () => void
}

// the page /verify-email#token=..., opened from the email (admin-server/src/auth/verify_email.rs)
function VerifyEmail({ session, onLoggedIn }: VerifyEmailProps) {
  const token = new URLSearchParams(useLocation().hash.slice(1)).get('token') ?? ''

  return (
    <main className="mx-auto max-w-md p-4">
      <h1 className="mb-4 text-xl font-semibold">Verify your email</h1>
      {/* key: another link opened in the same tab starts again from zero */}
      {token ? (
        <VerifyLink key={token} token={token} session={session} onLoggedIn={onLoggedIn} />
      ) : (
        <DeadLink session={session} />
      )}
      <a href="/" className="mt-6 block text-sm underline">
        Go to the game
      </a>
    </main>
  )
}

// uses the link as soon as the page opens
function VerifyLink({ token, session, onLoggedIn }: VerifyEmailProps & { token: string }) {
  const [error, setError] = useState<ApiError | null>(null)
  const [state, setState] = useState<'verifying' | 'failed' | 'verified'>('verifying')
  const started = useRef(false)

  async function verify() {
    setState('verifying')
    const newError = await postJson('/api/auth/verify-email', { token })
    setError(newError)
    setState(newError ? 'failed' : 'verified')
    if (!newError) onLoggedIn()
  }

  useEffect(() => {
    // in dev, StrictMode runs effects twice: the second request would find a used link
    if (started.current) return
    started.current = true
    verify()
  }, [])

  if (state === 'verifying') return <p role="status">Verifying...</p>
  if (state === 'verified') return <p role="status">Your account has just been verified. You are now logged in.</p>
  if (error?.code === 'invalid_link') return <DeadLink session={session} />

  // another problem (server unavailable): the link still works
  return (
    <div className="flex flex-col gap-4">
      {error && <ErrorText>{error.message}</ErrorText>}
      <Button onClick={verify}>Try again</Button>
    </div>
  )
}

// expired, already used (for example the page was reloaded), or incomplete link
function DeadLink({ session }: { session: Session }) {
  const [email, setEmail] = useState('')

  return (
    <div className="flex flex-col gap-4">
      <ErrorText>This link has expired or was already used.</ErrorText>
      <p>
        {session.status === 'loggedIn'
          ? `You are logged in as ${session.user.username}. If your email is already verified, there is nothing more to do.`
          : 'If your email is already verified, just log in.'}{' '}
        Otherwise, ask for a new link:
      </p>
      <TextField
        label="Email"
        type="email"
        name="email"
        autoComplete="email"
        maxLength={254}
        value={email}
        onChange={(event) => setEmail(event.target.value)}
      />
      <ResendVerification key={email} email={email} />
    </div>
  )
}

export default VerifyEmail

import { useState } from 'react'
import { useLocation } from 'react-router'
import { postJson, type ApiError } from '../api.ts'
import ResendVerification from '../auth/ResendVerification.tsx'
import Button from '../ui/Button.tsx'
import ErrorText from '../ui/ErrorText.tsx'
import TextField from '../ui/TextField.tsx'

// the page /verify-email#token=..., opened from the email (admin-server/src/verify_email.rs)
function VerifyEmail() {
  const token = new URLSearchParams(useLocation().hash.slice(1)).get('token') ?? ''

  return (
    <main className="mx-auto max-w-md p-4">
      <h1 className="mb-4 text-xl font-semibold">Verify your email</h1>
      {/* key: another link opened in the same tab starts again from zero */}
      <VerifyLink key={token} token={token} />
      <a href="/" className="mt-6 block text-sm underline">
        Back to the game
      </a>
    </main>
  )
}

function VerifyLink({ token }: { token: string }) {
  const [error, setError] = useState<ApiError | null>(null)
  const [state, setState] = useState<'ready' | 'sending' | 'verified'>('ready')
  const [email, setEmail] = useState('')

  // only on a click, never when the page loads: some mail programs open the links by themselves
  async function verify() {
    setError(null)
    setState('sending')
    const newError = await postJson('/api/auth/verify-email', { token })
    setError(newError)
    setState(newError ? 'ready' : 'verified')
  }

  if (state === 'verified') return <p role="status">Your email is verified. You can now log in.</p>

  if (!token || error?.code === 'invalid_link') {
    return (
      <div className="flex flex-col gap-4">
        <ErrorText>This link has expired or was already used.</ErrorText>
        <p>If your email is already verified, just log in. Otherwise, ask for a new link:</p>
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

  return (
    <div className="flex flex-col gap-4">
      <p>Click the button to finish creating your account.</p>
      <Button onClick={verify} disabled={state === 'sending'}>
        {state === 'sending' ? 'Verifying...' : 'Verify my email'}
      </Button>
      {/* another problem (server unavailable): the link still works, the player can try again */}
      {error && <ErrorText>{error.message}</ErrorText>}
    </div>
  )
}

export default VerifyEmail

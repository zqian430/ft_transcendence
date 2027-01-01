import { useState } from 'react'
import { postJson, type ApiError } from '../api.ts'
import ErrorText from '../ui/ErrorText.tsx'
import { useCooldown } from './useCooldown.ts'

// asks for a new verification email. Give it key={email} if the email can change:
// the message "sent" is only about this one. justSent: register has just sent an email
function ResendVerification({ email, justSent }: { email: string; justSent?: boolean }) {
  const [error, setError] = useState<ApiError | null>(null)
  const [state, setState] = useState<'idle' | 'sending' | 'sent'>('idle')

  const { seconds, startCooldown } = useCooldown(justSent)

  async function resend() {
    setError(null)
    setState('sending')
    const newError = await postJson('/api/auth/resend-verification', { email })
    setError(newError)
    setState(newError ? 'idle' : 'sent')
    if (!newError) startCooldown()
  }

  return (
    <div className="text-sm">
      <button
        type="button"
        onClick={resend}
        disabled={!email || state === 'sending' || seconds > 0}
        className="font-medium underline disabled:opacity-50"
      >
        {state === 'sending' ? 'Sending...' : 'Send a new verification email'}
        {seconds > 0 && ` (in ${seconds} s)`}
      </button>
      {/* "if": the server does not say whether the account exists or is already verified */}
      {state === 'sent' && (
        <p role="status" className="mt-1">
          If this account still has to be verified, an email is on its way. Use the link of the last one you
          received. You can get up to 5 emails per hour.
        </p>
      )}
      {error && <ErrorText>{error.message}</ErrorText>}
    </div>
  )
}

export default ResendVerification

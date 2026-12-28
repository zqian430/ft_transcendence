import { useState } from 'react'
import { postJson, type ApiError } from '../api.ts'
import ErrorText from '../ui/ErrorText.tsx'

// asks for a new verification email. Give it key={email} if the email can change:
// the message "sent" is only about this one
function ResendVerification({ email }: { email: string }) {
  const [error, setError] = useState<ApiError | null>(null)
  const [state, setState] = useState<'idle' | 'sending' | 'sent'>('idle')

  async function resend() {
    setError(null)
    setState('sending')
    const newError = await postJson('/api/auth/resend-verification', { email })
    setError(newError)
    setState(newError ? 'idle' : 'sent')
  }

  return (
    <div className="text-sm">
      <button
        type="button"
        onClick={resend}
        disabled={!email || state === 'sending'}
        className="font-medium underline disabled:opacity-50"
      >
        {state === 'sending' ? 'Sending...' : 'Send a new verification email'}
      </button>
      {/* "if": the server does not say whether the account exists or is already verified */}
      {state === 'sent' && (
        <p role="status" className="mt-1">
          If this account still has to be verified, a new email is on its way. Only its link works now.
        </p>
      )}
      {error && <ErrorText>{error.message}</ErrorText>}
    </div>
  )
}

export default ResendVerification

import { useState, type FormEvent } from 'react'
import { postJson, type ApiError } from '../api.ts'
import Button from '../ui/Button.tsx'
import ErrorText from '../ui/ErrorText.tsx'
import TextField from '../ui/TextField.tsx'
import { useCooldown } from './useCooldown.ts'

type ForgotPasswordFormProps = {
  email: string
  onEmailChange: (email: string) => void
}

// asks for an email with a link to choose a new password
function ForgotPasswordForm({ email, onEmailChange }: ForgotPasswordFormProps) {
  const [error, setError] = useState<ApiError | null>(null)
  const [sending, setSending] = useState(false)
  // the email that was just used: after a typing mistake, the correct one does not have to wait
  const [sentTo, setSentTo] = useState<string | null>(null)
  const { seconds, startCooldown } = useCooldown()
  const sent = sentTo === email
  const waiting = sent && seconds > 0

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    // the old messages are about the previous try
    setError(null)
    setSentTo(null)
    setSending(true)
    const newError = await postJson('/api/auth/forgot-password', { email })
    setSending(false)

    if (newError) return setError(newError)
    setSentTo(email)
    startCooldown()
  }

  return (
    <form className="flex flex-col gap-4" onSubmit={handleSubmit}>
      <TextField
        label="Email"
        type="email"
        name="email"
        autoComplete="email"
        required
        maxLength={254}
        value={email}
        onChange={(event) => onEmailChange(event.target.value)}
        hint="We will send you a link to choose a new password"
        error={error?.field === 'email' ? error.message : undefined}
      />
      {error && !error.field && <ErrorText>{error.message}</ErrorText>}
      {/* "if": the server does not say whether the account exists */}
      {sent && (
        <p role="status" className="text-sm">
          If this email has an account, a link is on its way. It works for 30 minutes. Use the last one you
          received: you can get up to 5 emails per hour.
        </p>
      )}
      <Button type="submit" disabled={sending || waiting}>
        {sending ? 'Sending...' : 'Send the link'}
        {waiting && ` (in ${seconds} s)`}
      </Button>
    </form>
  )
}

export default ForgotPasswordForm

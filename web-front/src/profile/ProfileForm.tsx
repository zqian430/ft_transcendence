import { useId, useState, type FormEvent } from 'react'
import { putJson, type ApiError } from '../api.ts'
import Button from '../ui/Button.tsx'
import ErrorText from '../ui/ErrorText.tsx'
import TextField from '../ui/TextField.tsx'
import type { User } from './Profile.tsx'

type ProfileFormProps = {
  // the values shown when the form opens
  user: User
  // the server has saved the changes
  onSaved: () => void
  onCancel: () => void
}

function ProfileForm({ user, onSaved, onCancel }: ProfileFormProps) {
  const [error, setError] = useState<ApiError | null>(null)
  const [sending, setSending] = useState(false)
  const bioId = useId()

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    // we send the form ourselves, the page must not reload
    event.preventDefault()
    const form = new FormData(event.currentTarget)

    // the old error is about the previous try
    setError(null)
    setSending(true)
    const newError = await putJson('/api/users/me', {
      username: form.get('username'),
      bio: form.get('bio'),
    })
    setSending(false)

    if (newError) setError(newError)
    else onSaved()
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
        defaultValue={user.username}
        error={error?.field === 'username' ? error.message : undefined}
      />
      <div>
        <label htmlFor={bioId} className="mb-1 block text-sm font-medium">
          Bio
        </label>
        <textarea
          id={bioId}
          name="bio"
          rows={4}
          maxLength={200}
          defaultValue={user.bio}
          className="w-full rounded border border-slate-300 px-3 py-2"
        />
        <p className="mt-1 text-sm text-slate-500">200 characters maximum, can be empty</p>
      </div>
      {/* every error that is not already shown under the username */}
      {error && error.field !== 'username' && <ErrorText>{error.message}</ErrorText>}
      <Button type="submit" disabled={sending}>
        {sending ? 'Saving...' : 'Save'}
      </Button>
      <button type="button" onClick={onCancel} className="text-sm underline">
        Cancel
      </button>
    </form>
  )
}

export default ProfileForm

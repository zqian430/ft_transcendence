import { useState, type FormEvent } from 'react'
import { postJson } from '../api.ts'
import Button from '../ui/Button.tsx'
import TextField from '../ui/TextField.tsx'

// sends a friend request to a username. The new line appears by itself in the panel:
// the server tells every open tab that the list has changed
function AddFriend() {
  const [error, setError] = useState('')
  const [sending, setSending] = useState(false)

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    // we send the form ourselves, the page must not reload
    event.preventDefault()
    const form = event.currentTarget

    setError('')
    setSending(true)
    const newError = await postJson('/api/friends', { username: new FormData(form).get('friend') })
    setSending(false)

    if (newError) setError(newError.message)
    else form.reset()
  }

  return (
    <form className="flex flex-col gap-2" onSubmit={handleSubmit}>
      {/* another player's name, not a login: the browser and Bitwarden must not offer our accounts */}
      <TextField
        label="Add a friend"
        name="friend"
        placeholder="Username"
        autoComplete="off"
        data-bwignore
        required
        error={error}
      />
      <Button type="submit" disabled={sending}>
        {sending ? 'Sending...' : 'Send a request'}
      </Button>
    </form>
  )
}

export default AddFriend

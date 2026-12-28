import { useState } from 'react'
import { postJson, putJson, sendDelete, type ApiError } from '../api.ts'
import Button from '../ui/Button.tsx'
import ErrorText from '../ui/ErrorText.tsx'
import type { Friend } from './useFriends.ts'

type FriendButtonProps = {
  // the player whose profile is shown
  user: { id: number; username: string }
  // our own list, the same as in the panel: null while we are not connected
  friends: Friend[] | null
}

// on the profile of another player: add them, answer their request, or remove them
function FriendButton({ user, friends }: FriendButtonProps) {
  const [error, setError] = useState<ApiError | null>(null)
  const [sending, setSending] = useState(false)

  // we do not know yet if they are a friend
  if (!friends) return null

  // undefined: they are not in our list
  const status = friends.find((friend) => friend.id === user.id)?.status

  // the buttons do not change here: the server tells us when the list has changed
  async function run(request: Promise<ApiError | null>) {
    setSending(true)
    setError(await request)
    setSending(false)
  }

  const add = () => run(postJson('/api/friends', { username: user.username }))
  const accept = () => run(putJson(`/api/friends/${user.id}`, {}))
  // refuses a request, cancels ours or removes a friend
  const remove = () => run(sendDelete(`/api/friends/${user.id}`))

  const removeText = { friend: 'Remove friend', received: 'Refuse', sent: 'Cancel my request' }

  return (
    <div className="flex flex-col gap-2">
      {!status && (
        <Button variant="accent" onClick={add} disabled={sending}>
          Add friend
        </Button>
      )}
      {status === 'received' && (
        <Button variant="accent" onClick={accept} disabled={sending}>
          Accept friend request
        </Button>
      )}
      {status && (
        <button type="button" onClick={remove} disabled={sending} className="text-sm underline disabled:opacity-50">
          {removeText[status]}
        </button>
      )}
      {error && <ErrorText>{error.message}</ErrorText>}
    </div>
  )
}

export default FriendButton

import { useEffect, useState } from 'react'
import FriendButton from '../friends/FriendButton.tsx'
import type { Friend } from '../friends/useFriends.ts'
import Button from '../ui/Button.tsx'
import AvatarPicker from './AvatarPicker.tsx'
import { tellProfileChanged } from './profileChanged.ts'
import ProfileForm from './ProfileForm.tsx'

// what GET /api/users/{id} returns
export type User = { id: number; username: string; bio: string; member_since: string }

type ProfileProps = {
  // whose profile to show, from the URL
  id: string
  // the logged-in player looks at their own profile: they can edit it
  own: boolean
  // the friends of the logged-in player
  friends: Friend[] | null
}

function Profile({ id, own, friends }: ProfileProps) {
  const [user, setUser] = useState<User | null>(null)
  const [message, setMessage] = useState('Loading...')
  const [editing, setEditing] = useState(false)
  // changes after each new picture: another URL, so the browser loads the image again
  const [avatarVersion, setAvatarVersion] = useState(0)

  async function load() {
    try {
      const response = await fetch(`/api/users/${id}`)
      if (response.ok) setUser(await response.json())
      else setMessage(response.status === 404 ? 'This player does not exist.' : 'Server unavailable')
    } catch {
      // the server cannot be reached, or its answer is not JSON
      setMessage('Server unavailable')
    }
  }

  // once, when the profile appears
  useEffect(() => {
    load()
  }, [])

  if (!user) return <p>{message}</p>

  if (editing) {
    return (
      <ProfileForm
        user={user}
        onCancel={() => setEditing(false)}
        onSaved={async () => {
          // shows what the server has saved, not what was typed
          await load()
          setEditing(false)
          tellProfileChanged()
        }}
      />
    )
  }

  return (
    <div className="flex flex-col gap-4">
      <div className="flex items-center gap-4">
        {/* alt="": the name is written next to it, a screen reader must not say it twice */}
        <img
          src={`/api/users/${user.id}/avatar?v=${avatarVersion}`}
          alt=""
          className="size-16 shrink-0 rounded-full"
        />
        <div>
          <h1 className="text-xl font-semibold">{user.username}</h1>
          <p className="text-sm text-slate-500">Member since {user.member_since}</p>
          {own && (
            <AvatarPicker
              onSaved={() => {
                setAvatarVersion(avatarVersion + 1)
                tellProfileChanged()
              }}
            />
          )}
        </div>
      </div>
      {/* pre-line keeps the line breaks, break-words cuts a very long word */}
      <p className="break-words whitespace-pre-line">{user.bio || 'No bio yet.'}</p>
      {own ? (
        <Button onClick={() => setEditing(true)}>Edit my profile</Button>
      ) : (
        <FriendButton user={user} friends={friends} />
      )}
    </div>
  )
}

export default Profile

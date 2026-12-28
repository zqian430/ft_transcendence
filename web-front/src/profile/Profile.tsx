import { useEffect, useState } from 'react'
import FriendButton from '../friends/FriendButton.tsx'
import type { Friend } from '../friends/useFriends.ts'
import AchievementList from '../games/AchievementList.tsx'
import GameHistory from '../games/GameHistory.tsx'
import StatsSummary from '../games/StatsSummary.tsx'
import { usePlayerGames } from '../games/usePlayerGames.ts'
import Button from '../ui/Button.tsx'
import Card from '../ui/Card.tsx'
import Modal from '../ui/Modal.tsx'
import AvatarPicker from './AvatarPicker.tsx'
import LevelAvatar, { XP_PER_LEVEL } from './LevelAvatar.tsx'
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
  const playerGames = usePlayerGames(id)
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

  if (!user) return <Card>{message}</Card>

  const avatarUrl = `/api/users/${user.id}/avatar?v=${avatarVersion}`
  const stats = playerGames && playerGames !== 'error' ? playerGames.stats : null

  return (
    <>
      <Card>
        <div className="flex flex-col items-center gap-x-6 gap-y-4 text-center @xl:flex-row @xl:text-left">
          <LevelAvatar src={avatarUrl} stats={stats} />
          <div className="min-w-0 flex-1">
            <h1 className="text-2xl font-bold break-words">{user.username}</h1>
            {stats && (
              <p className="text-sm font-medium text-orange-700">
                Level {stats.level} · {stats.xp % XP_PER_LEVEL} / {XP_PER_LEVEL} XP
              </p>
            )}
            <p className="text-sm text-slate-500">Member since {user.member_since}</p>
            {/* pre-line keeps the line breaks, break-words cuts a very long word */}
            <p className="mt-2 break-words whitespace-pre-line">{user.bio || 'No bio yet.'}</p>
          </div>
          <div className="shrink-0">
            {own ? (
              <Button variant="accent" onClick={() => setEditing(true)}>
                Edit my profile
              </Button>
            ) : (
              <FriendButton user={user} friends={friends} />
            )}
          </div>
        </div>
      </Card>

      {!playerGames && <Card>Loading...</Card>}
      {playerGames === 'error' && <Card>The games cannot be shown for now.</Card>}
      {playerGames && playerGames !== 'error' && (
        <>
          <StatsSummary stats={playerGames.stats} />
          {/* side by side when there is room, the history takes two thirds */}
          <div className="grid items-start gap-4 @3xl:grid-cols-[2fr_1fr]">
            <GameHistory games={playerGames.games} own={own} />
            <AchievementList achievements={playerGames.achievements} />
          </div>
        </>
      )}

      {editing && (
        <Modal title="Edit my profile" onClose={() => setEditing(false)}>
          <div className="mb-4 flex items-center gap-4">
            <img src={avatarUrl} alt="" className="size-16 shrink-0 rounded-full" />
            <AvatarPicker
              onSaved={() => {
                setAvatarVersion(avatarVersion + 1)
                tellProfileChanged()
              }}
            />
          </div>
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
        </Modal>
      )}
    </>
  )
}

export default Profile

import { useParams } from 'react-router'
import type { Session } from '../auth/useSession.ts'
import type { Friend } from '../friends/useFriends.ts'
import Profile from '../profile/Profile.tsx'

type ProfilePageProps = {
  session: Session
  friends: Friend[] | null
  onSessionChange: () => void
}

// the page /users/:id: only a logged-in player can see a profile
function ProfilePage({ session, friends, onSessionChange }: ProfilePageProps) {
  const { id = '' } = useParams()

  return (
    <main className="mx-auto max-w-md p-4">
      {session.status === 'loading' && <p>Loading...</p>}
      {session.status === 'error' && <p>Server unavailable</p>}
      {session.status === 'loggedOut' && <p>Log in to see this profile.</p>}
      {session.status === 'loggedIn' && (
        // key: another id is another profile, so React starts again from zero
        <Profile key={id} id={id} own={String(session.user.id) === id} friends={friends} onSaved={onSessionChange} />
      )}
      <a href="/" className="mt-6 block text-sm underline">
        Back to the game
      </a>
    </main>
  )
}

export default ProfilePage

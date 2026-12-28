import { useParams } from 'react-router'
import type { Session } from '../auth/useSession.ts'
import type { Friend } from '../friends/useFriends.ts'
import Profile from '../profile/Profile.tsx'
import Card from '../ui/Card.tsx'
import PageCover from '../ui/PageCover.tsx'

type ProfilePageProps = {
  session: Session
  friends: Friend[] | null
}

// the page /users/:id: only a logged-in player can see a profile
function ProfilePage({ session, friends }: ProfilePageProps) {
  const { id = '' } = useParams()

  return (
    <main className="min-h-dvh bg-slate-100">
      <PageCover />
      {/* @container: the content adapts to its own width, smaller when the friends panel is open */}
      <div className="@container relative mx-auto -mt-16 flex max-w-5xl flex-col gap-4 px-4 pb-8">
        {session.status === 'loading' && <Card>Loading...</Card>}
        {session.status === 'error' && <Card>Server unavailable</Card>}
        {session.status === 'loggedOut' && <Card>Log in to see this profile.</Card>}
        {session.status === 'loggedIn' && (
          // key: another id is another profile, so React starts again from zero
          <Profile key={id} id={id} own={String(session.user.id) === id} friends={friends} />
        )}
      </div>
    </main>
  )
}

export default ProfilePage

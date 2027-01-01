import type { Session } from '../auth/useSession.ts'
import Leaderboard from '../games/Leaderboard.tsx'
import Card from '../ui/Card.tsx'
import PageCover from '../ui/PageCover.tsx'

// the page /stats: only a logged-in player can see the leaderboard
function Stats({ session }: { session: Session }) {
  return (
    <main className="min-h-dvh bg-slate-100">
      <PageCover>
        <h1 className="text-3xl font-bold">Leaderboard</h1>
        <p className="mt-1 text-slate-300">A win gives 100 XP, a loss 25 XP.</p>
      </PageCover>
      {/* @container: the content adapts to its own width, smaller when the friends panel is open */}
      <div className="@container relative mx-auto -mt-16 max-w-5xl px-4 pb-8">
        {session.status === 'loading' && <Card>Loading...</Card>}
        {session.status === 'error' && <Card>Server unavailable</Card>}
        {session.status === 'loggedOut' && <Card>Log in to see the leaderboard.</Card>}
        {session.status === 'loggedIn' && <Leaderboard userId={session.user.id} />}
      </div>
    </main>
  )
}

export default Stats

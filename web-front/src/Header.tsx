import { useState } from 'react'
import { NavLink } from 'react-router'
import AuthModal from './auth/AuthModal.tsx'
import type { Session } from './auth/useSession.ts'
import FriendsPanel from './friends/FriendsPanel.tsx'
import type { Friend } from './friends/useFriends.ts'
import Button from './ui/Button.tsx'

const linkStyle = 'rounded px-3 py-1.5 text-sm font-medium hover:bg-slate-700'

// a link to one of our pages, highlighted when it is the current one
function PageLink({ to, children }: { to: string; children: string }) {
  return (
    <NavLink to={to} className={({ isActive }) => `${linkStyle} ${isActive ? 'bg-slate-700' : ''}`}>
      {children}
    </NavLink>
  )
}

type HeaderProps = {
  session: Session
  friends: Friend[] | null
  // after a login or a logout: asks the server again who is logged in
  onSessionChange: () => void
}

function Header({ session, friends, onSessionChange }: HeaderProps) {
  const [loginOpen, setLoginOpen] = useState(false)

  return (
    <header className="flex items-center justify-between gap-2 bg-slate-900 px-4 py-3 text-white">
      <nav aria-label="Main" className="flex gap-1">
        {/* the game is another page, outside React: a normal link */}
        <a href="/" className={linkStyle}>
          Play
        </a>
        <PageLink to="/stats">Leaderboard</PageLink>
        {session.status === 'loggedIn' && <PageLink to={`/users/${session.user.id}`}>My profile</PageLink>}
      </nav>
      {session.status === 'error' && <span className="text-sm">Server unavailable</span>}
      {session.status === 'loggedOut' && (
        <Button variant="light" onClick={() => setLoginOpen(true)}>
          Log in
        </Button>
      )}
      {session.status === 'loggedIn' && (
        <FriendsPanel user={session.user} friends={friends} onSessionChange={onSessionChange} />
      )}
      {loginOpen && (
        <AuthModal
          onClose={() => setLoginOpen(false)}
          onLoggedIn={() => {
            setLoginOpen(false)
            onSessionChange()
          }}
        />
      )}
    </header>
  )
}

export default Header

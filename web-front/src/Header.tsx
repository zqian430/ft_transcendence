import { useState } from 'react'
import AuthModal from './auth/AuthModal.tsx'
import type { Session } from './auth/useSession.ts'
import FriendsPanel from './friends/FriendsPanel.tsx'
import type { Friend } from './friends/useFriends.ts'
import Button from './ui/Button.tsx'

function sessionText(session: Session): string {
  switch (session.status) {
    case 'loading':
      return 'Loading...'
    case 'loggedIn':
      return `Logged in as ${session.user.username}`
    case 'loggedOut':
      return 'Not logged in'
    case 'error':
      return 'Server unavailable'
  }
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
    <header className="flex items-center justify-between bg-slate-900 p-4 text-white">
      <span>{sessionText(session)}</span>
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

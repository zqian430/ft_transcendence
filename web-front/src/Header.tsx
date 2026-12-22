import { useState } from 'react'
import { postJson } from './api.ts'
import AuthModal from './auth/AuthModal.tsx'
import type { Session } from './auth/useSession.ts'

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
  // after a login or a logout: asks the server again who is logged in
  onSessionChange: () => void
}

// same look for the two buttons of the header
const headerButton = 'rounded bg-white px-3 py-1 text-slate-900 hover:bg-slate-200'

function Header({ session, onSessionChange }: HeaderProps) {
  const [loginOpen, setLoginOpen] = useState(false)

  async function logOut() {
    // even if it failed, onSessionChange shows what the server thinks
    await postJson('/api/auth/logout', {})
    onSessionChange()
  }

  return (
    <header className="flex items-center justify-between bg-slate-900 p-4 text-white">
      <span>{sessionText(session)}</span>
      {session.status === 'loggedOut' && (
        <button type="button" onClick={() => setLoginOpen(true)} className={headerButton}>
          Log in
        </button>
      )}
      {session.status === 'loggedIn' && (
        <button type="button" onClick={logOut} className={headerButton}>
          Log out
        </button>
      )}
      <AuthModal
        open={loginOpen}
        onClose={() => setLoginOpen(false)}
        onLoggedIn={() => {
          setLoginOpen(false)
          onSessionChange()
        }}
      />
    </header>
  )
}

export default Header

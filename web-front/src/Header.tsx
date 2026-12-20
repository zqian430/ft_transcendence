import type { Session } from './useSession.ts'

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

function Header({ session }: { session: Session }) {
  return <header>{sessionText(session)}</header>
}

export default Header

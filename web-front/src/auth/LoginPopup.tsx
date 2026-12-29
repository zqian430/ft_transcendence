import { useEffect, useRef, useState } from 'react'
import FriendsPanel from '../friends/FriendsPanel.tsx'
import { useFriends } from '../friends/useFriends.ts'
import AuthModal from './AuthModal.tsx'
import { takeGoogleError } from './googleError.ts'
import ServerDown from './ServerDown.tsx'
import { fetchSession, type User } from './useSession.ts'

// what the game can call: window.openLogin(), window.setInGame(true)
declare global {
  interface Window {
    openLogin: () => void
    setInGame: (inGame: boolean) => void
  }
}

// starting the game blocks the page for a few seconds: a popup shown during that time
// would be frozen. The game removes its "Loading ..." screen once it has started
// (game-front/src/remove_loading.rs): this waits for that moment.
function gameStarted(): Promise<void> {
  return new Promise((resolve) => {
    if (!document.getElementById('loading-screen')) return resolve()
    // called each time a child of <body> is added or removed
    const observer = new MutationObserver(() => {
      if (!document.getElementById('loading-screen')) {
        observer.disconnect()
        resolve()
      }
    })
    observer.observe(document.body, { childList: true })
  })
}

// read once, when the page loads
const initialGoogleError = takeGoogleError()

// what the platform adds on the game page: the login popup, the friends panel,
// or a full screen message if the server is down
function LoginPopup() {
  const [open, setOpen] = useState(false)
  // null: nobody is logged in
  const [user, setUser] = useState<User | null>(null)
  // the account the game is connected with: it stays the same after a logout
  const gameUserId = useRef<number | undefined>(undefined)
  // a match is being played: the friends panel is hidden
  const [inGame, setInGame] = useState(false)
  const friends = useFriends(user?.id, checkSession)
  const [serverDown, setServerDown] = useState(false)
  const [googleError, setGoogleError] = useState(initialGoogleError)

  // asks the server who is logged in, then shows the right thing
  async function checkSession() {
    const session = await fetchSession()
    if (session.status === 'loggedIn') {
      // the game would keep the connection, the deck and the chat of the previous player
      if (gameUserId.current !== undefined && gameUserId.current !== session.user.id) {
        window.location.reload()
        return
      }
      gameUserId.current = session.user.id
    }
    // the popup and the panel wait for the game, the "server down" screen does not
    if (session.status !== 'error') await gameStarted()
    setServerDown(session.status === 'error')
    setUser(session.status === 'loggedIn' ? session.user : null)
    if (session.status === 'loggedOut') setOpen(true)
  }

  useEffect(() => {
    // the game can open the popup too, for example if the session has expired
    window.openLogin = () => setOpen(true)
    // called when a match starts and ends (game-front/src/page.rs)
    window.setInGame = setInGame
    checkSession()
  }, [])

  return (
    <>
      {serverDown && <ServerDown onRetry={checkSession} />}
      {user && (
        <FriendsPanel user={user} friends={friends} onSessionChange={checkSession} onGamePage inGame={inGame} />
      )}
      {open && (
        <AuthModal
          googleError={googleError}
          // no onClose: the game cannot be played without an account
          onLoggedIn={() => {
            setOpen(false)
            // the panel needs the player's name and id
            checkSession()
            setGoogleError('')
            // the game listens to it, then asks /api/auth/game-token
            window.dispatchEvent(new Event('loggedin'))
          }}
        />
      )}
    </>
  )
}

export default LoginPopup

// entry point loaded by the game page (game-front/index.html), not by our pages:
// <script type="module" src="/web/assets/popup.js"></script>
import { StrictMode, useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import AuthModal from './AuthModal.tsx'
// ?inline: the CSS comes as a string inside popup.js, so the game page needs no <link>
import css from './index.css?inline'
import { fetchSession } from './useSession.ts'

// what the game can call: window.openLogin()
declare global {
  interface Window {
    openLogin: () => void
  }
}

function LoginPopup() {
  const [open, setOpen] = useState(false)

  useEffect(() => {
    // the game can open the popup too, for example if the session has expired
    window.openLogin = () => setOpen(true)
    // when the page opens: a player who is not logged in gets the popup
    fetchSession().then((session) => {
      if (session.status === 'loggedOut') setOpen(true)
    })
  }, [])

  return (
    <AuthModal
      open={open}
      // no onClose: the game cannot be played without an account
      onLoggedIn={() => {
        setOpen(false)
        // the game listens to it, then asks /api/auth/game-token
        window.dispatchEvent(new Event('loggedin'))
      }}
    />
  )
}

const style = document.createElement('style')
style.textContent = css
document.head.append(style)

// our own place in the page, next to the game's canvas
const root = document.createElement('div')
document.body.append(root)

createRoot(root).render(
  <StrictMode>
    <LoginPopup />
  </StrictMode>,
)

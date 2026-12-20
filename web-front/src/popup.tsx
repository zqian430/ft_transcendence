// entry point loaded by the game page (game-front/index.html), not by our pages:
// <script type="module" src="/web/assets/popup.js"></script>
import { StrictMode, useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import AuthModal from './AuthModal.tsx'
// ?inline: the CSS comes as a string inside popup.js, so the game page needs no <link>
import css from './index.css?inline'

// what the game can call: window.openLogin()
declare global {
  interface Window {
    openLogin: () => void
  }
}

function LoginPopup() {
  const [open, setOpen] = useState(false)

  // the game opens the popup, for example from a button of the lobby
  useEffect(() => {
    window.openLogin = () => setOpen(true)
  }, [])

  return (
    <AuthModal
      open={open}
      onClose={() => setOpen(false)}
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

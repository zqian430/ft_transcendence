import { postJson } from '../api.ts'
import Button from '../ui/Button.tsx'

type LogoutButtonProps = {
  // the server has answered: ask it again who is logged in
  onSessionChange: () => void
}

function LogoutButton({ onSessionChange }: LogoutButtonProps) {
  async function logOut() {
    // even if it failed: the parent then shows what the server thinks
    await postJson('/api/auth/logout', {})
    onSessionChange()
  }

  return (
    <Button variant="light" onClick={logOut}>
      Log out
    </Button>
  )
}

export default LogoutButton

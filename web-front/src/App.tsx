import { BrowserRouter, Route, Routes } from 'react-router'
import Header from './Header.tsx'
import ApiTests from './pages/ApiTests.tsx'
import NotFound from './pages/NotFound.tsx'
import ProfilePage from './pages/ProfilePage.tsx'
import ResetPassword from './pages/ResetPassword.tsx'
import Stats from './pages/Stats.tsx'
import Status from './pages/Status.tsx'
import VerifyEmail from './pages/VerifyEmail.tsx'
import { useSession } from './auth/useSession.ts'
import { useFriends } from './friends/useFriends.ts'

// each URL used in production must also be declared in nginx.conf.template
function App() {
  const { session, refreshSession } = useSession()
  const friends = useFriends(session.status === 'loggedIn' ? session.user.id : undefined, refreshSession)

  return (
    <BrowserRouter>
      <Header session={session} friends={friends} onSessionChange={refreshSession} />
      <Routes>
        <Route path="/stats" element={<Stats session={session} />} />
        <Route path="/status" element={<Status />} />
        <Route path="/verify-email" element={<VerifyEmail session={session} onLoggedIn={refreshSession} />} />
        <Route path="/reset-password" element={<ResetPassword onSessionChange={refreshSession} />} />
        <Route path="/users/:id" element={<ProfilePage session={session} friends={friends} />} />
        {/* only with npm run dev: these tests create accounts */}
        {import.meta.env.DEV && <Route path="/api-tests" element={<ApiTests />} />}
        <Route path="*" element={<NotFound />} />
      </Routes>
    </BrowserRouter>
  )
}

export default App

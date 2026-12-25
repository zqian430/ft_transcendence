import { BrowserRouter, Route, Routes } from 'react-router'
import Header from './Header.tsx'
import ApiTests from './pages/ApiTests.tsx'
import NotFound from './pages/NotFound.tsx'
import ProfilePage from './pages/ProfilePage.tsx'
import Stats from './pages/Stats.tsx'
import Status from './pages/Status.tsx'
import { useSession } from './auth/useSession.ts'

// each URL used in production must also be declared in nginx.conf.template
function App() {
  const { session, refreshSession } = useSession()

  return (
    <BrowserRouter>
      <Header session={session} onSessionChange={refreshSession} />
      <Routes>
        <Route path="/stats" element={<Stats />} />
        <Route path="/status" element={<Status />} />
        <Route
          path="/users/:id"
          element={<ProfilePage session={session} onSessionChange={refreshSession} />}
        />
        {/* only with npm run dev: these tests create accounts */}
        {import.meta.env.DEV && <Route path="/api-tests" element={<ApiTests />} />}
        <Route path="*" element={<NotFound />} />
      </Routes>
    </BrowserRouter>
  )
}

export default App

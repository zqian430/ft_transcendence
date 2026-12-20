import { BrowserRouter, Route, Routes } from 'react-router'
import Header from './Header.tsx'
import NotFound from './pages/NotFound.tsx'
import Stats from './pages/Stats.tsx'
import Status from './pages/Status.tsx'
import { useSession } from './useSession.ts'

// each URL used here must also be declared in nginx.conf.template
function App() {
  const session = useSession()

  return (
    <BrowserRouter>
      <Header session={session} />
      <Routes>
        <Route path="/stats" element={<Stats />} />
        <Route path="/status" element={<Status />} />
        <Route path="*" element={<NotFound />} />
      </Routes>
    </BrowserRouter>
  )
}

export default App

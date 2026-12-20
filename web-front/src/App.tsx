import { BrowserRouter, Route, Routes } from 'react-router'
import NotFound from './pages/NotFound.tsx'
import Stats from './pages/Stats.tsx'

// each URL used here must also be declared in nginx.conf.template
function App() {
  return (
    <BrowserRouter>
      <Routes>
        <Route path="/stats" element={<Stats />} />
        <Route path="*" element={<NotFound />} />
      </Routes>
    </BrowserRouter>
  )
}

export default App

import { Routes, Route } from 'react-router-dom'
import { Toaster } from 'react-hot-toast'
import Layout from './components/Layout'
import Login from './pages/Login'
import Dashboard from './pages/Dashboard'
import Incidents from './pages/Incidents'
import GraphView from './pages/GraphView'
import Telemetry from './pages/Telemetry'
import VendorComparison from './pages/VendorComparison'
import UserGuide from './pages/UserGuide'
import UserManagement from './pages/UserManagement'
import AlertConfig from './pages/AlertConfig'
import AuditLogs from './pages/AuditLogs'
import { useAuthStore } from './store/authStore'

function App() {
  const { isAuthenticated } = useAuthStore()

  if (!isAuthenticated) {
    return (
      <>
        <Login />
        <Toaster position="top-right" />
      </>
    )
  }

  return (
    <>
      <Layout>
        <Routes>
          <Route path="/" element={<Dashboard />} />
          <Route path="/incidents" element={<Incidents />} />
          <Route path="/graph" element={<GraphView />} />
          <Route path="/telemetry" element={<Telemetry />} />
          <Route path="/compare" element={<VendorComparison />} />
          <Route path="/docs" element={<UserGuide />} />
          <Route path="/users" element={<UserManagement />} />
          <Route path="/alerts" element={<AlertConfig />} />
          <Route path="/audit" element={<AuditLogs />} />
        </Routes>
      </Layout>
      <Toaster position="top-right" />
    </>
  )
}

export default App

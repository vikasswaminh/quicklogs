import axios from 'axios'
import toast from 'react-hot-toast'

const API_BASE_URL = import.meta.env.VITE_API_URL || 'http://localhost:8080'

export const apiClient = axios.create({
  baseURL: API_BASE_URL,
  headers: {
    'Content-Type': 'application/json',
  },
})

// Response interceptor for error handling
apiClient.interceptors.response.use(
  (response) => response,
  (error) => {
    const message = error.response?.data?.error || 'An error occurred'
    toast.error(message)
    return Promise.reject(error)
  }
)

// Health check
export const healthCheck = () => apiClient.get('/health')

// Dashboard
export const getDashboardMetrics = () => apiClient.get('/api/v1/dashboard/metrics')
export const getSummaries = () => apiClient.get('/api/v1/dashboard/summaries')
export const getIncidents = () => apiClient.get('/api/v1/dashboard/incidents')

// Incidents
export const listIncidents = () => apiClient.get('/api/v1/incidents')

// Graph
export const listNodes = () => apiClient.get('/api/v1/graph/nodes')
export const listEdges = () => apiClient.get('/api/v1/graph/edges')
export const getBlastRadius = (id: string) => apiClient.get(`/api/v1/graph/blast-radius/${id}`)

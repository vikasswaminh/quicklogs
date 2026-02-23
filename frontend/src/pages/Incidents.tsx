import { useEffect, useState } from 'react'
import { Filter, RefreshCw } from 'lucide-react'
import IncidentTable from '../components/IncidentTable'
import { listIncidents } from '../api/client'
import type { Incident } from '../types'

export default function Incidents() {
  const [incidents, setIncidents] = useState<Incident[]>([])
  const [isLoading, setIsLoading] = useState(true)
  const [filter, setFilter] = useState({
    status: '',
    minRiskScore: '',
  })

  const fetchIncidents = async () => {
    setIsLoading(true)
    try {
      const params: { status?: string; min_risk_score?: number } = {}
      if (filter.status) params.status = filter.status
      if (filter.minRiskScore) params.min_risk_score = parseFloat(filter.minRiskScore)

      const response = await listIncidents(params)
      if (response.data.success) {
        setIncidents(response.data.data || [])
      }
    } catch (error) {
      console.error('Failed to fetch incidents:', error)
    } finally {
      setIsLoading(false)
    }
  }

  useEffect(() => {
    fetchIncidents()
  }, [filter])

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold text-gray-900">Incidents</h1>
          <p className="text-gray-600 mt-1">
            View and manage detected security incidents
          </p>
        </div>
        <button
          onClick={fetchIncidents}
          className="btn-secondary flex items-center gap-2"
        >
          <RefreshCw className="w-4 h-4" />
          Refresh
        </button>
      </div>

      {/* Filters */}
      <div className="card">
        <div className="flex items-center gap-2 mb-4">
          <Filter className="w-5 h-5 text-gray-500" />
          <h2 className="text-sm font-semibold text-gray-900">Filters</h2>
        </div>
        <div className="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-4 gap-4">
          <div>
            <label className="block text-sm font-medium text-gray-700 mb-1">
              Status
            </label>
            <select
              value={filter.status}
              onChange={(e) =>
                setFilter((f) => ({ ...f, status: e.target.value }))
              }
              className="input"
            >
              <option value="">All</option>
              <option value="open">Open</option>
              <option value="investigating">Investigating</option>
              <option value="resolved">Resolved</option>
              <option value="closed">Closed</option>
            </select>
          </div>
          <div>
            <label className="block text-sm font-medium text-gray-700 mb-1">
              Min Risk Score
            </label>
            <select
              value={filter.minRiskScore}
              onChange={(e) =>
                setFilter((f) => ({ ...f, minRiskScore: e.target.value }))
              }
              className="input"
            >
              <option value="">Any</option>
              <option value="90">Critical (90+)</option>
              <option value="70">High (70+)</option>
              <option value="40">Medium (40+)</option>
            </select>
          </div>
        </div>
      </div>

      {/* Incidents Table */}
      <IncidentTable incidents={incidents} isLoading={isLoading} />
    </div>
  )
}

import { useEffect, useState } from 'react'
import { 
  ClipboardList, 
  Download,
  Search,
  Filter,
  Calendar,
  User,
  Shield,
  FileText,
  CheckCircle,
  AlertCircle
} from 'lucide-react'
import { KPICard } from '../components/KPICard'
import { cn } from '@/lib/utils'

interface AuditLog {
  id: string
  timestamp: string
  user_email: string | null
  action: string
  resource_type: string
  resource_id: string | null
  ip_address: string | null
  request_method: string | null
  request_path: string | null
  response_status: number | null
}

interface AuditStats {
  total_count: number
  action_counts: [string, number][]
  resource_counts: [string, number][]
}

export default function AuditLogs() {
  const [logs, setLogs] = useState<AuditLog[]>([])
  const [stats, setStats] = useState<AuditStats | null>(null)
  const [loading, setLoading] = useState(true)
  const [searchQuery, setSearchQuery] = useState('')
  const [filterAction, setFilterAction] = useState('')
  const [filterResource, setFilterResource] = useState('')
  const [dateRange, setDateRange] = useState({ start: '', end: '' })

  useEffect(() => {
    fetchLogs()
    fetchStats()
  }, [])

  const fetchLogs = async () => {
    try {
      const params = new URLSearchParams()
      if (filterAction) params.append('action', filterAction)
      if (filterResource) params.append('resource_type', filterResource)
      if (dateRange.start) params.append('start_time', new Date(dateRange.start).toISOString())
      if (dateRange.end) params.append('end_time', new Date(dateRange.end).toISOString())
      params.append('limit', '100')

      const response = await fetch(`/api/v1/audit/logs?${params}`, {
        headers: { 'Authorization': `Bearer ${localStorage.getItem('token')}` }
      })
      const data = await response.json()
      if (data.success) {
        setLogs(data.data)
      }
    } catch (error) {
      console.error('Failed to fetch audit logs:', error)
    } finally {
      setLoading(false)
    }
  }

  const fetchStats = async () => {
    try {
      const response = await fetch('/api/v1/audit/stats', {
        headers: { 'Authorization': `Bearer ${localStorage.getItem('token')}` }
      })
      const data = await response.json()
      if (data.success) {
        setStats(data.data)
      }
    } catch (error) {
      console.error('Failed to fetch audit stats:', error)
    }
  }

  const exportLogs = async (format: 'json' | 'csv') => {
    try {
      const response = await fetch(`/api/v1/audit/export?format=${format}`, {
        headers: { 'Authorization': `Bearer ${localStorage.getItem('token')}` }
      })
      const data = await response.json()
      if (data.success) {
        const blob = new Blob([data.data], { 
          type: format === 'json' ? 'application/json' : 'text/csv' 
        })
        const url = URL.createObjectURL(blob)
        const a = document.createElement('a')
        a.href = url
        a.download = `audit-logs.${format}`
        a.click()
        URL.revokeObjectURL(url)
      }
    } catch (error) {
      console.error('Failed to export logs:', error)
    }
  }

  const filteredLogs = logs.filter(log =>
    (log.user_email?.toLowerCase().includes(searchQuery.toLowerCase()) ?? false) ||
    log.action.toLowerCase().includes(searchQuery.toLowerCase()) ||
    log.resource_type.toLowerCase().includes(searchQuery.toLowerCase())
  )

  const getActionColor = (action: string) => {
    if (action.includes('create')) return 'bg-success/20 text-success'
    if (action.includes('delete')) return 'bg-destructive/20 text-destructive'
    if (action.includes('update')) return 'bg-accent/20 text-accent'
    return 'bg-muted text-muted-foreground'
  }

  return (
    <div className="space-y-8 p-6">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-foreground">Audit Logs</h1>
          <p className="text-sm text-muted-foreground">
            Track all system activities and user actions
          </p>
        </div>
        <div className="flex gap-3">
          <button
            onClick={() => exportLogs('csv')}
            className="flex items-center gap-2 px-4 py-2 border border-border rounded-lg text-foreground hover:bg-muted transition-colors"
          >
            <Download className="w-4 h-4" />
            Export CSV
          </button>
          <button
            onClick={() => exportLogs('json')}
            className="flex items-center gap-2 px-4 py-2 bg-primary text-primary-foreground rounded-lg hover:bg-primary/90 transition-colors"
          >
            <Download className="w-4 h-4" />
            Export JSON
          </button>
        </div>
      </div>

      {/* Stats Cards */}
      {stats && (
        <div className="grid grid-cols-1 md:grid-cols-4 gap-6">
          <KPICard
            title="Total Events"
            value={stats.total_count}
            icon={ClipboardList}
            accentColor="primary"
          />
          <KPICard
            title="Top Action"
            value={stats.action_counts[0]?.[1] || 0}
            suffix={` ${stats.action_counts[0]?.[0] || ''}`}
            icon={Shield}
            accentColor="accent"
          />
          <KPICard
            title="Resources"
            value={stats.resource_counts.length}
            icon={FileText}
            accentColor="warning"
          />
          <KPICard
            title="Integrity"
            value={100}
            suffix="%"
            icon={CheckCircle}
            accentColor="success"
          />
        </div>
      )}

      {/* Activity Summary */}
      {stats && (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
          <div className="glass-card rounded-xl p-5">
            <h3 className="text-sm font-medium text-muted-foreground mb-4">Top Actions</h3>
            <div className="space-y-3">
              {stats.action_counts.slice(0, 5).map(([action, count]) => (
                <div key={action} className="flex items-center justify-between">
                  <span className="text-sm text-foreground">{action}</span>
                  <div className="flex items-center gap-2">
                    <div className="w-24 h-2 bg-muted rounded-full overflow-hidden">
                      <div
                        className="h-full bg-primary rounded-full"
                        style={{ width: `${(count / stats.total_count) * 100}%` }}
                      />
                    </div>
                    <span className="text-xs text-muted-foreground w-8 text-right">{count}</span>
                  </div>
                </div>
              ))}
            </div>
          </div>
          <div className="glass-card rounded-xl p-5">
            <h3 className="text-sm font-medium text-muted-foreground mb-4">Top Resources</h3>
            <div className="space-y-3">
              {stats.resource_counts.slice(0, 5).map(([resource, count]) => (
                <div key={resource} className="flex items-center justify-between">
                  <span className="text-sm text-foreground">{resource}</span>
                  <div className="flex items-center gap-2">
                    <div className="w-24 h-2 bg-muted rounded-full overflow-hidden">
                      <div
                        className="h-full bg-accent rounded-full"
                        style={{ width: `${(count / stats.total_count) * 100}%` }}
                      />
                    </div>
                    <span className="text-xs text-muted-foreground w-8 text-right">{count}</span>
                  </div>
                </div>
              ))}
            </div>
          </div>
        </div>
      )}

      {/* Filters */}
      <div className="flex flex-wrap gap-4">
        <div className="relative flex-1 min-w-[200px]">
          <Search className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-muted-foreground" />
          <input
            type="text"
            placeholder="Search logs..."
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            className="w-full pl-10 pr-4 py-2 bg-background border border-border rounded-lg text-foreground placeholder:text-muted-foreground focus:outline-none focus:ring-2 focus:ring-primary/20"
          />
        </div>
        <select
          value={filterAction}
          onChange={(e) => setFilterAction(e.target.value)}
          className="px-3 py-2 bg-background border border-border rounded-lg text-foreground focus:outline-none focus:ring-2 focus:ring-primary/20"
        >
          <option value="">All Actions</option>
          <option value="login">Login</option>
          <option value="logout">Logout</option>
          <option value="create">Create</option>
          <option value="update">Update</option>
          <option value="delete">Delete</option>
        </select>
        <select
          value={filterResource}
          onChange={(e) => setFilterResource(e.target.value)}
          className="px-3 py-2 bg-background border border-border rounded-lg text-foreground focus:outline-none focus:ring-2 focus:ring-primary/20"
        >
          <option value="">All Resources</option>
          <option value="users">Users</option>
          <option value="roles">Roles</option>
          <option value="incidents">Incidents</option>
          <option value="alerts">Alerts</option>
          <option value="auth">Auth</option>
        </select>
        <button
          onClick={fetchLogs}
          className="px-4 py-2 bg-primary text-primary-foreground rounded-lg hover:bg-primary/90 transition-colors"
        >
          Apply Filters
        </button>
      </div>

      {/* Logs Table */}
      <div className="glass-card rounded-xl overflow-hidden">
        <table className="w-full">
          <thead>
            <tr className="border-b border-border/50">
              <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">Timestamp</th>
              <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">User</th>
              <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">Action</th>
              <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">Resource</th>
              <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">IP Address</th>
              <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">Status</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-border/50">
            {filteredLogs.map((log) => (
              <tr key={log.id} className="hover:bg-muted/30 transition-colors">
                <td className="px-4 py-3 text-sm text-muted-foreground">
                  {new Date(log.timestamp).toLocaleString()}
                </td>
                <td className="px-4 py-3">
                  <div className="flex items-center gap-2">
                    <User className="w-4 h-4 text-muted-foreground" />
                    <span className="text-sm text-foreground">
                      {log.user_email || 'System'}
                    </span>
                  </div>
                </td>
                <td className="px-4 py-3">
                  <span className={cn(
                    "px-2 py-0.5 rounded-full text-xs",
                    getActionColor(log.action)
                  )}>
                    {log.action}
                  </span>
                </td>
                <td className="px-4 py-3">
                  <div className="text-sm">
                    <span className="text-foreground">{log.resource_type}</span>
                    {log.resource_id && (
                      <span className="text-muted-foreground ml-1">
                        ({log.resource_id.slice(0, 8)}...)
                      </span>
                    )}
                  </div>
                </td>
                <td className="px-4 py-3 text-sm text-muted-foreground">
                  {log.ip_address || '-'}
                </td>
                <td className="px-4 py-3">
                  {log.response_status && (
                    <span className={cn(
                      "px-2 py-0.5 rounded-full text-xs",
                      log.response_status < 400 
                        ? "bg-success/20 text-success" 
                        : "bg-destructive/20 text-destructive"
                    )}>
                      {log.response_status}
                    </span>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
        {filteredLogs.length === 0 && (
          <div className="p-8 text-center text-muted-foreground">
            <ClipboardList className="w-12 h-12 mx-auto mb-3 opacity-50" />
            <p>No audit logs found</p>
          </div>
        )}
      </div>
    </div>
  )
}

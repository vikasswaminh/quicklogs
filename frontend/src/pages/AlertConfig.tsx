import { useEffect, useState } from 'react'
import { 
  Bell, 
  Plus, 
  Trash2, 
  Edit3, 
  Mail,
  MessageSquare,
  Webhook,
  Check,
  X,
  Play,
  AlertTriangle,
  Activity,
  Shield
} from 'lucide-react'
import { KPICard } from '../components/KPICard'
import { cn } from '@/lib/utils'

interface AlertRule {
  id: string
  name: string
  description: string
  is_active: boolean
  condition_type: string
  severity_threshold: string | null
  risk_score_min: number | null
  cooldown_minutes: number
  max_alerts_per_hour: number
  channels: AlertChannel[]
  created_at: string
}

interface AlertChannel {
  id: string
  name: string
  channel_type: string
  config: Record<string, any>
  is_active: boolean
}

interface Alert {
  id: string
  alert_rule_id: string
  status: 'fired' | 'acknowledged' | 'resolved'
  severity: string
  title: string
  description: string
  created_at: string
}

export default function AlertConfig() {
  const [rules, setRules] = useState<AlertRule[]>([])
  const [channels, setChannels] = useState<AlertChannel[]>([])
  const [alerts, setAlerts] = useState<Alert[]>([])
  const [loading, setLoading] = useState(true)
  const [showRuleModal, setShowRuleModal] = useState(false)
  const [showChannelModal, setShowChannelModal] = useState(false)
  const [activeTab, setActiveTab] = useState<'rules' | 'channels' | 'history'>('rules')

  // Form states
  const [newRule, setNewRule] = useState({
    name: '',
    description: '',
    condition_type: 'risk_score_threshold',
    risk_score_min: 70,
    severity_threshold: 'high',
    cooldown_minutes: 60,
    max_alerts_per_hour: 10,
    channel_ids: [] as string[]
  })

  const [newChannel, setNewChannel] = useState({
    name: '',
    channel_type: 'email',
    config: {}
  })

  useEffect(() => {
    fetchRules()
    fetchChannels()
    fetchAlerts()
  }, [])

  const fetchRules = async () => {
    try {
      const response = await fetch('/api/v1/alerting/rules', {
        headers: { 'Authorization': `Bearer ${localStorage.getItem('token')}` }
      })
      const data = await response.json()
      if (data.success) {
        setRules(data.data.map((r: any) => ({ ...r.rule, channels: r.channels })))
      }
    } catch (error) {
      console.error('Failed to fetch rules:', error)
    } finally {
      setLoading(false)
    }
  }

  const fetchChannels = async () => {
    try {
      const response = await fetch('/api/v1/alerting/channels', {
        headers: { 'Authorization': `Bearer ${localStorage.getItem('token')}` }
      })
      const data = await response.json()
      if (data.success) {
        setChannels(data.data)
      }
    } catch (error) {
      console.error('Failed to fetch channels:', error)
    }
  }

  const fetchAlerts = async () => {
    try {
      const response = await fetch('/api/v1/alerting/alerts?limit=50', {
        headers: { 'Authorization': `Bearer ${localStorage.getItem('token')}` }
      })
      const data = await response.json()
      if (data.success) {
        setAlerts(data.data)
      }
    } catch (error) {
      console.error('Failed to fetch alerts:', error)
    }
  }

  const createRule = async (e: React.FormEvent) => {
    e.preventDefault()
    try {
      const response = await fetch('/api/v1/alerting/rules', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'Authorization': `Bearer ${localStorage.getItem('token')}`
        },
        body: JSON.stringify({
          ...newRule,
          condition_config: {},
          schedule_enabled: false,
          schedule_config: {}
        })
      })
      const data = await response.json()
      if (data.success) {
        setShowRuleModal(false)
        setNewRule({
          name: '',
          description: '',
          condition_type: 'risk_score_threshold',
          risk_score_min: 70,
          severity_threshold: 'high',
          cooldown_minutes: 60,
          max_alerts_per_hour: 10,
          channel_ids: []
        })
        fetchRules()
      }
    } catch (error) {
      console.error('Failed to create rule:', error)
    }
  }

  const createChannel = async (e: React.FormEvent) => {
    e.preventDefault()
    try {
      const response = await fetch('/api/v1/alerting/channels', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'Authorization': `Bearer ${localStorage.getItem('token')}`
        },
        body: JSON.stringify(newChannel)
      })
      const data = await response.json()
      if (data.success) {
        setShowChannelModal(false)
        setNewChannel({ name: '', channel_type: 'email', config: {} })
        fetchChannels()
      }
    } catch (error) {
      console.error('Failed to create channel:', error)
    }
  }

  const toggleRule = async (ruleId: string) => {
    try {
      await fetch(`/api/v1/alerting/rules/${ruleId}/toggle`, {
        method: 'POST',
        headers: { 'Authorization': `Bearer ${localStorage.getItem('token')}` }
      })
      fetchRules()
    } catch (error) {
      console.error('Failed to toggle rule:', error)
    }
  }

  const deleteRule = async (ruleId: string) => {
    if (!confirm('Delete this alert rule?')) return
    try {
      await fetch(`/api/v1/alerting/rules/${ruleId}`, {
        method: 'DELETE',
        headers: { 'Authorization': `Bearer ${localStorage.getItem('token')}` }
      })
      fetchRules()
    } catch (error) {
      console.error('Failed to delete rule:', error)
    }
  }

  const testChannel = async (channelId: string) => {
    try {
      const response = await fetch(`/api/v1/alerting/channels/${channelId}/test`, {
        method: 'POST',
        headers: { 'Authorization': `Bearer ${localStorage.getItem('token')}` }
      })
      const data = await response.json()
      if (data.success) {
        alert('Test notification sent!')
      }
    } catch (error) {
      console.error('Failed to test channel:', error)
    }
  }

  const acknowledgeAlert = async (alertId: string) => {
    try {
      await fetch(`/api/v1/alerting/alerts/${alertId}/acknowledge`, {
        method: 'POST',
        headers: { 'Authorization': `Bearer ${localStorage.getItem('token')}` }
      })
      fetchAlerts()
    } catch (error) {
      console.error('Failed to acknowledge alert:', error)
    }
  }

  const getChannelIcon = (type: string) => {
    switch (type) {
      case 'email': return Mail
      case 'slack': return MessageSquare
      case 'webhook': return Webhook
      default: return Bell
    }
  }

  const activeRules = rules.filter(r => r.is_active).length
  const firedAlerts = alerts.filter(a => a.status === 'fired').length

  return (
    <div className="space-y-8 p-6">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-foreground">Alert Configuration</h1>
          <p className="text-sm text-muted-foreground">
            Configure alert rules and notification channels
          </p>
        </div>
        <div className="flex gap-3">
          <button
            onClick={() => setShowChannelModal(true)}
            className="flex items-center gap-2 px-4 py-2 border border-border rounded-lg text-foreground hover:bg-muted transition-colors"
          >
            <Plus className="w-4 h-4" />
            Add Channel
          </button>
          <button
            onClick={() => setShowRuleModal(true)}
            className="flex items-center gap-2 px-4 py-2 bg-primary text-primary-foreground rounded-lg hover:bg-primary/90 transition-colors"
          >
            <Plus className="w-4 h-4" />
            Add Rule
          </button>
        </div>
      </div>

      {/* KPI Cards */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
        <KPICard
          title="Alert Rules"
          value={rules.length}
          suffix={` (${activeRules} active)`}
          icon={Bell}
          accentColor="primary"
        />
        <KPICard
          title="Notification Channels"
          value={channels.length}
          icon={Mail}
          accentColor="accent"
        />
        <KPICard
          title="Fired Alerts"
          value={firedAlerts}
          icon={AlertTriangle}
          accentColor="warning"
        />
      </div>

      {/* Tabs */}
      <div className="flex gap-2 border-b border-border/50">
        {(['rules', 'channels', 'history'] as const).map((tab) => (
          <button
            key={tab}
            onClick={() => setActiveTab(tab)}
            className={cn(
              "px-4 py-2 text-sm font-medium capitalize border-b-2 transition-colors",
              activeTab === tab
                ? "border-primary text-primary"
                : "border-transparent text-muted-foreground hover:text-foreground"
            )}
          >
            {tab}
          </button>
        ))}
      </div>

      {/* Rules Tab */}
      {activeTab === 'rules' && (
        <div className="glass-card rounded-xl overflow-hidden">
          <table className="w-full">
            <thead>
              <tr className="border-b border-border/50">
                <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">Rule</th>
                <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">Condition</th>
                <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">Channels</th>
                <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">Status</th>
                <th className="px-4 py-3 text-right text-sm font-medium text-muted-foreground">Actions</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-border/50">
              {rules.map((rule) => (
                <tr key={rule.id} className="hover:bg-muted/30 transition-colors">
                  <td className="px-4 py-3">
                    <div>
                      <p className="text-sm font-medium text-foreground">{rule.name}</p>
                      <p className="text-xs text-muted-foreground">{rule.description}</p>
                    </div>
                  </td>
                  <td className="px-4 py-3">
                    <div className="text-sm text-muted-foreground">
                      {rule.condition_type === 'risk_score_threshold' && (
                        <span>Risk ≥ {rule.risk_score_min}</span>
                      )}
                      {rule.condition_type === 'incident_created' && (
                        <span>New incident</span>
                      )}
                      <span className="ml-2 text-xs">
                        ({rule.cooldown_min}m cooldown)
                      </span>
                    </div>
                  </td>
                  <td className="px-4 py-3">
                    <div className="flex gap-1">
                      {rule.channels.map((ch) => (
                        <span
                          key={ch.id}
                          className="px-2 py-0.5 rounded-full text-xs bg-accent/10 text-accent border border-accent/20"
                        >
                          {ch.name}
                        </span>
                      ))}
                    </div>
                  </td>
                  <td className="px-4 py-3">
                    <button
                      onClick={() => toggleRule(rule.id)}
                      className={cn(
                        "relative inline-flex h-5 w-9 rounded-full transition-colors",
                        rule.is_active ? "bg-success" : "bg-muted"
                      )}
                    >
                      <span
                        className={cn(
                          "inline-block h-4 w-4 transform rounded-full bg-white transition-transform",
                          rule.is_active ? "translate-x-5" : "translate-x-0.5"
                        )}
                      />
                    </button>
                  </td>
                  <td className="px-4 py-3 text-right">
                    <button
                      onClick={() => deleteRule(rule.id)}
                      className="p-1.5 text-destructive hover:bg-destructive/10 rounded-lg transition-colors"
                    >
                      <Trash2 className="w-4 h-4" />
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {/* Channels Tab */}
      {activeTab === 'channels' && (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
          {channels.map((channel) => {
            const Icon = getChannelIcon(channel.channel_type)
            return (
              <div key={channel.id} className="glass-card rounded-xl p-4">
                <div className="flex items-start justify-between mb-3">
                  <div className="flex items-center gap-3">
                    <div className="rounded-lg bg-primary/20 p-2">
                      <Icon className="w-4 h-4 text-primary" />
                    </div>
                    <div>
                      <p className="text-sm font-medium text-foreground">{channel.name}</p>
                      <p className="text-xs text-muted-foreground capitalize">{channel.channel_type}</p>
                    </div>
                  </div>
                  <span className={cn(
                    "w-2 h-2 rounded-full",
                    channel.is_active ? "bg-success" : "bg-muted"
                  )} />
                </div>
                <button
                  onClick={() => testChannel(channel.id)}
                  className="w-full flex items-center justify-center gap-2 px-3 py-2 text-sm text-muted-foreground hover:text-foreground hover:bg-muted rounded-lg transition-colors"
                >
                  <Play className="w-3 h-3" />
                  Test
                </button>
              </div>
            )
          })}
        </div>
      )}

      {/* History Tab */}
      {activeTab === 'history' && (
        <div className="glass-card rounded-xl overflow-hidden">
          <table className="w-full">
            <thead>
              <tr className="border-b border-border/50">
                <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">Alert</th>
                <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">Severity</th>
                <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">Status</th>
                <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">Time</th>
                <th className="px-4 py-3 text-right text-sm font-medium text-muted-foreground">Actions</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-border/50">
              {alerts.map((alert) => (
                <tr key={alert.id} className="hover:bg-muted/30 transition-colors">
                  <td className="px-4 py-3">
                    <div>
                      <p className="text-sm font-medium text-foreground">{alert.title}</p>
                      <p className="text-xs text-muted-foreground">{alert.description}</p>
                    </div>
                  </td>
                  <td className="px-4 py-3">
                    <span className={cn(
                      "px-2 py-0.5 rounded-full text-xs",
                      alert.severity === 'critical' ? "bg-destructive/20 text-destructive" :
                      alert.severity === 'high' ? "bg-warning/20 text-warning" :
                      alert.severity === 'medium' ? "bg-accent/20 text-accent" :
                      "bg-muted text-muted-foreground"
                    )}>
                      {alert.severity}
                    </span>
                  </td>
                  <td className="px-4 py-3">
                    <span className={cn(
                      "px-2 py-0.5 rounded-full text-xs",
                      alert.status === 'fired' ? "bg-destructive/20 text-destructive" :
                      alert.status === 'acknowledged' ? "bg-warning/20 text-warning" :
                      "bg-success/20 text-success"
                    )}>
                      {alert.status}
                    </span>
                  </td>
                  <td className="px-4 py-3 text-sm text-muted-foreground">
                    {new Date(alert.created_at).toLocaleString()}
                  </td>
                  <td className="px-4 py-3 text-right">
                    {alert.status === 'fired' && (
                      <button
                        onClick={() => acknowledgeAlert(alert.id)}
                        className="px-3 py-1 text-xs bg-primary/20 text-primary rounded-lg hover:bg-primary/30 transition-colors"
                      >
                        Acknowledge
                      </button>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {/* Create Rule Modal */}
      {showRuleModal && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-sm">
          <div className="glass-card w-full max-w-lg rounded-xl p-6 max-h-[90vh] overflow-y-auto">
            <h2 className="text-lg font-semibold text-foreground mb-4">Create Alert Rule</h2>
            <form onSubmit={createRule} className="space-y-4">
              <div>
                <label className="block text-sm font-medium text-muted-foreground mb-1">Name</label>
                <input
                  type="text"
                  required
                  value={newRule.name}
                  onChange={(e) => setNewRule({ ...newRule, name: e.target.value })}
                  className="w-full px-3 py-2 bg-background border border-border rounded-lg text-foreground focus:outline-none focus:ring-2 focus:ring-primary/20"
                />
              </div>
              <div>
                <label className="block text-sm font-medium text-muted-foreground mb-1">Description</label>
                <textarea
                  value={newRule.description}
                  onChange={(e) => setNewRule({ ...newRule, description: e.target.value })}
                  className="w-full px-3 py-2 bg-background border border-border rounded-lg text-foreground focus:outline-none focus:ring-2 focus:ring-primary/20"
                  rows={2}
                />
              </div>
              <div>
                <label className="block text-sm font-medium text-muted-foreground mb-1">Condition Type</label>
                <select
                  value={newRule.condition_type}
                  onChange={(e) => setNewRule({ ...newRule, condition_type: e.target.value })}
                  className="w-full px-3 py-2 bg-background border border-border rounded-lg text-foreground focus:outline-none focus:ring-2 focus:ring-primary/20"
                >
                  <option value="risk_score_threshold">Risk Score Threshold</option>
                  <option value="incident_created">Incident Created</option>
                  <option value="agent_offline">Agent Offline</option>
                  <option value="anomaly_detected">Anomaly Detected</option>
                </select>
              </div>
              {newRule.condition_type === 'risk_score_threshold' && (
                <div>
                  <label className="block text-sm font-medium text-muted-foreground mb-1">
                    Risk Score Min: {newRule.risk_score_min}
                  </label>
                  <input
                    type="range"
                    min="0"
                    max="100"
                    value={newRule.risk_score_min}
                    onChange={(e) => setNewRule({ ...newRule, risk_score_min: parseInt(e.target.value) })}
                    className="w-full"
                  />
                </div>
              )}
              <div className="grid grid-cols-2 gap-4">
                <div>
                  <label className="block text-sm font-medium text-muted-foreground mb-1">Cooldown (minutes)</label>
                  <input
                    type="number"
                    value={newRule.cooldown_minutes}
                    onChange={(e) => setNewRule({ ...newRule, cooldown_minutes: parseInt(e.target.value) })}
                    className="w-full px-3 py-2 bg-background border border-border rounded-lg text-foreground focus:outline-none focus:ring-2 focus:ring-primary/20"
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium text-muted-foreground mb-1">Max/Hour</label>
                  <input
                    type="number"
                    value={newRule.max_alerts_per_hour}
                    onChange={(e) => setNewRule({ ...newRule, max_alerts_per_hour: parseInt(e.target.value) })}
                    className="w-full px-3 py-2 bg-background border border-border rounded-lg text-foreground focus:outline-none focus:ring-2 focus:ring-primary/20"
                  />
                </div>
              </div>
              <div>
                <label className="block text-sm font-medium text-muted-foreground mb-1">Channels</label>
                <div className="space-y-2">
                  {channels.map((ch) => (
                    <label key={ch.id} className="flex items-center gap-2">
                      <input
                        type="checkbox"
                        checked={newRule.channel_ids.includes(ch.id)}
                        onChange={(e) => {
                          if (e.target.checked) {
                            setNewRule({ ...newRule, channel_ids: [...newRule.channel_ids, ch.id] })
                          } else {
                            setNewRule({ ...newRule, channel_ids: newRule.channel_ids.filter(id => id !== ch.id) })
                          }
                        }}
                        className="rounded border-border"
                      />
                      <span className="text-sm text-foreground">{ch.name}</span>
                    </label>
                  ))}
                </div>
              </div>
              <div className="flex gap-3 pt-4">
                <button
                  type="button"
                  onClick={() => setShowRuleModal(false)}
                  className="flex-1 px-4 py-2 border border-border rounded-lg text-foreground hover:bg-muted transition-colors"
                >
                  Cancel
                </button>
                <button
                  type="submit"
                  className="flex-1 px-4 py-2 bg-primary text-primary-foreground rounded-lg hover:bg-primary/90 transition-colors"
                >
                  Create Rule
                </button>
              </div>
            </form>
          </div>
        </div>
      )}

      {/* Create Channel Modal */}
      {showChannelModal && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-sm">
          <div className="glass-card w-full max-w-md rounded-xl p-6">
            <h2 className="text-lg font-semibold text-foreground mb-4">Add Notification Channel</h2>
            <form onSubmit={createChannel} className="space-y-4">
              <div>
                <label className="block text-sm font-medium text-muted-foreground mb-1">Name</label>
                <input
                  type="text"
                  required
                  value={newChannel.name}
                  onChange={(e) => setNewChannel({ ...newChannel, name: e.target.value })}
                  className="w-full px-3 py-2 bg-background border border-border rounded-lg text-foreground focus:outline-none focus:ring-2 focus:ring-primary/20"
                />
              </div>
              <div>
                <label className="block text-sm font-medium text-muted-foreground mb-1">Type</label>
                <select
                  value={newChannel.channel_type}
                  onChange={(e) => setNewChannel({ ...newChannel, channel_type: e.target.value })}
                  className="w-full px-3 py-2 bg-background border border-border rounded-lg text-foreground focus:outline-none focus:ring-2 focus:ring-primary/20"
                >
                  <option value="email">Email</option>
                  <option value="slack">Slack</option>
                  <option value="webhook">Webhook</option>
                </select>
              </div>
              <div className="flex gap-3 pt-4">
                <button
                  type="button"
                  onClick={() => setShowChannelModal(false)}
                  className="flex-1 px-4 py-2 border border-border rounded-lg text-foreground hover:bg-muted transition-colors"
                >
                  Cancel
                </button>
                <button
                  type="submit"
                  className="flex-1 px-4 py-2 bg-primary text-primary-foreground rounded-lg hover:bg-primary/90 transition-colors"
                >
                  Add Channel
                </button>
              </div>
            </form>
          </div>
        </div>
      )}
    </div>
  )
}

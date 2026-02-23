export interface Summary {
  id: string
  identity: string
  event_type: string
  count: number
  baseline_score: number
  agent_id: string
  created_at: string
}

export interface Incident {
  id: string
  identities: string[]
  pattern: string
  risk_score: number
  status: string
  detected_at: string
}

export interface GraphNode {
  id: string
  label: string
  node_type: string
  risk_score: number
}

export interface GraphEdge {
  id: string
  source: string
  target: string
  relationship: string
}

export interface DashboardMetrics {
  summaries_received: number
  anomalies_received: number
  incidents_created: number
  data_reduction_percent: number
  active_agents: number
}

export interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

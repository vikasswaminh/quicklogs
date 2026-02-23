import { formatDistanceToNow } from 'date-fns'
import type { Incident } from '../types'
import { cn } from '@/lib/utils'

interface IncidentTableProps {
  incidents: Incident[]
  isLoading?: boolean
}

export default function IncidentTable({ incidents, isLoading }: IncidentTableProps) {
  if (isLoading) {
    return (
      <div className="glass-card rounded-xl overflow-hidden">
        <div className="animate-pulse space-y-4 p-4">
          {[...Array(5)].map((_, i) => (
            <div key={i} className="h-12 bg-muted/50 rounded-lg" />
          ))}
        </div>
      </div>
    )
  }

  return (
    <div className="glass-card rounded-xl overflow-hidden">
      <div className="overflow-x-auto">
        <table className="w-full">
          <thead>
            <tr className="border-b border-border/50">
              <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">
                Pattern
              </th>
              <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">
                Identities
              </th>
              <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">
                Risk Score
              </th>
              <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">
                Status
              </th>
              <th className="px-4 py-3 text-left text-sm font-medium text-muted-foreground">
                Detected
              </th>
            </tr>
          </thead>
          <tbody className="divide-y divide-border/50">
            {incidents.length === 0 ? (
              <tr>
                <td
                  colSpan={5}
                  className="px-4 py-8 text-center text-muted-foreground"
                >
                  No incidents found
                </td>
              </tr>
            ) : (
              incidents.map((incident) => (
                <tr key={incident.id} className="hover:bg-muted/30 transition-colors">
                  <td className="px-4 py-3">
                    <div>
                      <p className="text-sm font-medium text-foreground capitalize">
                        {incident.attack_pattern.replace(/_/g, ' ')}
                      </p>
                      <p className="text-xs text-muted-foreground mt-0.5 font-mono">
                        {incident.id.slice(0, 8)}...
                      </p>
                    </div>
                  </td>
                  <td className="px-4 py-3">
                    <div className="flex flex-wrap gap-1">
                      {incident.identities_involved.slice(0, 3).map((identity) => (
                        <span
                          key={identity}
                          className="inline-flex items-center px-2 py-0.5 rounded text-xs font-medium bg-muted text-muted-foreground border border-border/50"
                        >
                          {identity}
                        </span>
                      ))}
                      {incident.identities_involved.length > 3 && (
                        <span className="text-xs text-muted-foreground">
                          +{incident.identities_involved.length - 3} more
                        </span>
                      )}
                    </div>
                  </td>
                  <td className="px-4 py-3">
                    <RiskBadge score={incident.risk_score} />
                  </td>
                  <td className="px-4 py-3">
                    <StatusIndicator status={incident.status} />
                  </td>
                  <td className="px-4 py-3">
                    <span className="text-sm text-muted-foreground">
                      {formatDistanceToNow(new Date(incident.detected_at), {
                        addSuffix: true,
                      })}
                    </span>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  )
}

function RiskBadge({ score }: { score: number }) {
  const getStyles = () => {
    if (score >= 90) return 'bg-destructive/20 text-destructive border-destructive/30'
    if (score >= 70) return 'bg-warning/20 text-warning border-warning/30'
    if (score >= 40) return 'bg-accent/20 text-accent border-accent/30'
    return 'bg-success/20 text-success border-success/30'
  }
  
  return (
    <span className={cn(
      "inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium border",
      getStyles()
    )}>
      {score.toFixed(1)}
    </span>
  )
}

function StatusIndicator({ status }: { status: string }) {
  const styles = {
    open: 'bg-destructive/20 text-destructive border-destructive/30',
    investigating: 'bg-warning/20 text-warning border-warning/30',
    resolved: 'bg-success/20 text-success border-success/30',
    closed: 'bg-muted text-muted-foreground border-border',
  }
  
  const labels = {
    open: 'Open',
    investigating: 'Investigating',
    resolved: 'Resolved',
    closed: 'Closed',
  }
  
  return (
    <span className={cn(
      "inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium border",
      styles[status as keyof typeof styles] || styles.closed
    )}>
      <span className={cn(
        "w-1.5 h-1.5 rounded-full mr-1.5",
        status === 'open' ? 'bg-destructive' :
        status === 'investigating' ? 'bg-warning' :
        status === 'resolved' ? 'bg-success' :
        'bg-muted-foreground'
      )} />
      {labels[status as keyof typeof labels] || status}
    </span>
  )
}

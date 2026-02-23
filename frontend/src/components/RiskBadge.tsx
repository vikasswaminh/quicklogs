interface RiskBadgeProps {
  score: number
  showLabel?: boolean
}

export default function RiskBadge({ score, showLabel = true }: RiskBadgeProps) {
  const getRiskLevel = (score: number) => {
    if (score >= 90) return { label: 'Critical', className: 'badge-critical' }
    if (score >= 70) return { label: 'High', className: 'badge-high' }
    if (score >= 40) return { label: 'Medium', className: 'badge-medium' }
    return { label: 'Low', className: 'badge-low' }
  }

  const { label, className } = getRiskLevel(score)

  return (
    <div className="flex items-center gap-2">
      <div className="w-16 bg-gray-200 rounded-full h-2">
        <div
          className={`h-2 rounded-full ${
            score >= 90
              ? 'bg-red-600'
              : score >= 70
              ? 'bg-orange-500'
              : score >= 40
              ? 'bg-yellow-500'
              : 'bg-green-500'
          }`}
          style={{ width: `${score}%` }}
        />
      </div>
      {showLabel && <span className={className}>{label}</span>}
      <span className="text-sm font-medium text-gray-700">{score.toFixed(1)}</span>
    </div>
  )
}

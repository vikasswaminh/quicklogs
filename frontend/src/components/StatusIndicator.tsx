interface StatusIndicatorProps {
  status: 'open' | 'investigating' | 'resolved' | 'closed'
}

const statusConfig = {
  open: { label: 'Open', className: 'bg-red-100 text-red-800 border-red-200' },
  investigating: { label: 'Investigating', className: 'bg-yellow-100 text-yellow-800 border-yellow-200' },
  resolved: { label: 'Resolved', className: 'bg-green-100 text-green-800 border-green-200' },
  closed: { label: 'Closed', className: 'bg-gray-100 text-gray-800 border-gray-200' },
}

export default function StatusIndicator({ status }: StatusIndicatorProps) {
  const config = statusConfig[status]

  return (
    <span
      className={`inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium border ${config.className}`}
    >
      <span className="w-1.5 h-1.5 mr-1.5 rounded-full bg-current" />
      {config.label}
    </span>
  )
}

import { useState } from 'react'
import { Send, Code, Trash2 } from 'lucide-react'
import { ingestEvent } from '../api/client'
import toast from 'react-hot-toast'

const eventTemplates = [
  {
    name: 'Auth Failure',
    event: {
      source: 'auth-service',
      identity: 'user@example.com',
      event_type: 'auth_failure',
      severity: 'medium',
      metadata: { ip: '192.168.1.100', reason: 'invalid_password' },
    },
  },
  {
    name: 'Suspicious Login',
    event: {
      source: 'login-service',
      identity: 'admin@example.com',
      event_type: 'suspicious_login',
      severity: 'high',
      metadata: { ip: '10.0.0.5', location: 'unknown', time: 'unusual' },
    },
  },
  {
    name: 'File Access',
    event: {
      source: 'file-server',
      identity: 'employee@example.com',
      event_type: 'file_access',
      severity: 'low',
      metadata: { file: '/data/sensitive.doc', action: 'read' },
    },
  },
  {
    name: 'Privilege Escalation',
    event: {
      source: 'system',
      identity: 'attacker@external.com',
      event_type: 'privilege_escalation',
      severity: 'critical',
      metadata: { from: 'user', to: 'admin', method: 'exploit' },
    },
  },
]

export default function Telemetry() {
  const [eventJson, setEventJson] = useState('')
  const [isSubmitting, setIsSubmitting] = useState(false)

  const handleSubmit = async () => {
    if (!eventJson.trim()) {
      toast.error('Please enter event JSON')
      return
    }

    setIsSubmitting(true)
    try {
      const event = JSON.parse(eventJson)
      const response = await ingestEvent(event)
      
      if (response.data.success) {
        toast.success('Event ingested successfully!')
        setEventJson('')
      } else {
        toast.error(response.data.error || 'Failed to ingest event')
      }
    } catch (e) {
      if (e instanceof SyntaxError) {
        toast.error('Invalid JSON format')
      } else {
        toast.error('Failed to send event')
      }
    } finally {
      setIsSubmitting(false)
    }
  }

  const loadTemplate = (template: typeof eventTemplates[0]) => {
    setEventJson(JSON.stringify(template.event, null, 2))
    toast.success(`Loaded template: ${template.name}`)
  }

  const clearForm = () => {
    setEventJson('')
    toast.success('Form cleared')
  }

  return (
    <div className="space-y-6">
      {/* Header */}
      <div>
        <h1 className="text-2xl font-bold text-gray-900">Telemetry Explorer</h1>
        <p className="text-gray-600 mt-1">
          Send test events to the ingestion pipeline
        </p>
      </div>

      {/* Templates */}
      <div className="card">
        <h2 className="text-sm font-semibold text-gray-900 mb-3">
          Quick Templates
        </h2>
        <div className="flex flex-wrap gap-2">
          {eventTemplates.map((template) => (
            <button
              key={template.name}
              onClick={() => loadTemplate(template)}
              className="px-3 py-1.5 text-sm bg-gray-100 hover:bg-gray-200 rounded-lg transition-colors"
            >
              {template.name}
            </button>
          ))}
        </div>
      </div>

      {/* Event Input */}
      <div className="card">
        <div className="flex items-center justify-between mb-4">
          <div className="flex items-center gap-2">
            <Code className="w-5 h-5 text-gray-500" />
            <h2 className="text-lg font-semibold text-gray-900">
              Event JSON
            </h2>
          </div>
          <button
            onClick={clearForm}
            className="text-sm text-red-600 hover:text-red-700 flex items-center gap-1"
          >
            <Trash2 className="w-4 h-4" />
            Clear
          </button>
        </div>

        <textarea
          value={eventJson}
          onChange={(e) => setEventJson(e.target.value)}
          placeholder={`{
  "source": "your-service",
  "identity": "user@example.com",
  "event_type": "auth_failure",
  "severity": "medium",
  "metadata": {
    "ip": "192.168.1.1",
    "reason": "invalid_password"
  }
}`}
          className="w-full h-64 px-4 py-3 font-mono text-sm bg-gray-900 text-green-400 rounded-lg focus:ring-2 focus:ring-primary-500 outline-none resize-none"
        />

        <div className="mt-4 flex items-center justify-between">
          <div className="text-sm text-gray-500">
            <p>Required fields: source, identity, event_type, severity</p>
            <p>Optional: timestamp, metadata</p>
          </div>
          <button
            onClick={handleSubmit}
            disabled={isSubmitting}
            className="btn-primary flex items-center gap-2"
          >
            {isSubmitting ? (
              <>
                <div className="w-4 h-4 border-2 border-white border-t-transparent rounded-full animate-spin" />
                Sending...
              </>
            ) : (
              <>
                <Send className="w-4 h-4" />
                Send Event
              </>
            )}
          </button>
        </div>
      </div>

      {/* Schema Reference */}
      <div className="card">
        <h2 className="text-lg font-semibold text-gray-900 mb-4">
          Event Schema Reference
        </h2>
        <div className="overflow-x-auto">
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b border-gray-200">
                <th className="text-left py-2 font-semibold text-gray-700">
                  Field
                </th>
                <th className="text-left py-2 font-semibold text-gray-700">
                  Type
                </th>
                <th className="text-left py-2 font-semibold text-gray-700">
                  Required
                </th>
                <th className="text-left py-2 font-semibold text-gray-700">
                  Description
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-gray-100">
              <tr>
                <td className="py-2 font-mono text-gray-900">source</td>
                <td className="py-2 text-gray-600">string</td>
                <td className="py-2">
                  <span className="badge badge-critical">Yes</span>
                </td>
                <td className="py-2 text-gray-600">Source system/component</td>
              </tr>
              <tr>
                <td className="py-2 font-mono text-gray-900">identity</td>
                <td className="py-2 text-gray-600">string</td>
                <td className="py-2">
                  <span className="badge badge-critical">Yes</span>
                </td>
                <td className="py-2 text-gray-600">User/system identity</td>
              </tr>
              <tr>
                <td className="py-2 font-mono text-gray-900">event_type</td>
                <td className="py-2 text-gray-600">string</td>
                <td className="py-2">
                  <span className="badge badge-critical">Yes</span>
                </td>
                <td className="py-2 text-gray-600">Type of event</td>
              </tr>
              <tr>
                <td className="py-2 font-mono text-gray-900">severity</td>
                <td className="py-2 text-gray-600">
                  critical|high|medium|low|info
                </td>
                <td className="py-2">
                  <span className="badge badge-critical">Yes</span>
                </td>
                <td className="py-2 text-gray-600">Event severity level</td>
              </tr>
              <tr>
                <td className="py-2 font-mono text-gray-900">timestamp</td>
                <td className="py-2 text-gray-600">ISO8601</td>
                <td className="py-2">
                  <span className="badge badge-low">No</span>
                </td>
                <td className="py-2 text-gray-600">
                  Event time (default: now)
                </td>
              </tr>
              <tr>
                <td className="py-2 font-mono text-gray-900">metadata</td>
                <td className="py-2 text-gray-600">object</td>
                <td className="py-2">
                  <span className="badge badge-low">No</span>
                </td>
                <td className="py-2 text-gray-600">Additional event data</td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </div>
  )
}

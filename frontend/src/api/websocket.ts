import { useEffect, useRef } from 'react'
import { useDashboardStore } from '../store/dashboardStore'
import { useAuthStore } from '../store/authStore'
import type { RealtimeMessage, Incident } from '../types'
import toast from 'react-hot-toast'

const WS_URL = import.meta.env.VITE_WS_URL || 'ws://localhost:8080/ws'

export const useWebSocket = () => {
  const wsRef = useRef<WebSocket | null>(null)
  const { token } = useAuthStore()
  const { setWsConnected, addRealtimeIncident } = useDashboardStore()

  useEffect(() => {
    if (!token) return

    const connect = () => {
      const ws = new WebSocket(WS_URL)
      wsRef.current = ws

      ws.onopen = () => {
        console.log('WebSocket connected')
        setWsConnected(true)
        toast.success('Real-time updates connected')
      }

      ws.onmessage = (event) => {
        try {
          const message: RealtimeMessage = JSON.parse(event.data)
          handleMessage(message)
        } catch (e) {
          console.error('Failed to parse WebSocket message:', e)
        }
      }

      ws.onerror = (error) => {
        console.error('WebSocket error:', error)
        setWsConnected(false)
      }

      ws.onclose = () => {
        console.log('WebSocket disconnected')
        setWsConnected(false)
        // Reconnect after 5 seconds
        setTimeout(connect, 5000)
      }
    }

    const handleMessage = (message: RealtimeMessage) => {
      switch (message.type) {
        case 'NewIncident':
          addRealtimeIncident(message.data as Incident)
          toast.success('New incident detected!', {
            icon: '🚨',
          })
          break
        case 'RiskScoreUpdate':
          console.log('Risk score update:', message.data)
          break
        case 'EventRate':
          console.log('Event rate:', message.data)
          break
        case 'SystemStatus':
          console.log('System status:', message.data)
          break
        default:
          console.log('Unknown message type:', message)
      }
    }

    connect()

    return () => {
      wsRef.current?.close()
    }
  }, [token, setWsConnected, addRealtimeIncident])

  const sendPing = () => {
    if (wsRef.current?.readyState === WebSocket.OPEN) {
      wsRef.current.send('ping')
    }
  }

  return { sendPing }
}

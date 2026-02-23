import { create } from 'zustand'
import type { DashboardMetrics, DashboardSummary, Incident } from '../types'

interface DashboardState {
  metrics: DashboardMetrics | null;
  summary: DashboardSummary | null;
  realtimeIncidents: Incident[];
  isLoading: boolean;
  error: string | null;
  wsConnected: boolean;
  setMetrics: (metrics: DashboardMetrics) => void;
  setSummary: (summary: DashboardSummary) => void;
  addRealtimeIncident: (incident: Incident) => void;
  setLoading: (loading: boolean) => void;
  setError: (error: string | null) => void;
  setWsConnected: (connected: boolean) => void;
  clearRealtime: () => void;
}

export const useDashboardStore = create<DashboardState>((set) => ({
  metrics: null,
  summary: null,
  realtimeIncidents: [],
  isLoading: false,
  error: null,
  wsConnected: false,
  setMetrics: (metrics) => set({ metrics }),
  setSummary: (summary) => set({ summary }),
  addRealtimeIncident: (incident) =>
    set((state) => ({
      realtimeIncidents: [incident, ...state.realtimeIncidents].slice(0, 50),
    })),
  setLoading: (isLoading) => set({ isLoading }),
  setError: (error) => set({ error }),
  setWsConnected: (wsConnected) => set({ wsConnected }),
  clearRealtime: () => set({ realtimeIncidents: [] }),
}))

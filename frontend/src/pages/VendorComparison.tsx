import { useState } from 'react'
import { 
  Scale, 
  DollarSign, 
  Zap, 
  Shield, 
  Database, 
  Cloud,
  Check,
  X,
  HelpCircle,
  TrendingDown,
  Server,
  Activity,
  Lock,
  Cpu,
  Globe,
  ChevronDown,
  ChevronUp,
  Award
} from 'lucide-react'
import { KPICard } from '../components/KPICard'
import { cn } from '@/lib/utils'

interface Vendor {
  id: string
  name: string
  logo: string
  tagline: string
  monthlyCost: number
  costPerGB: number
  dataRetention: string
  deployment: string
  edgeProcessing: boolean
  aiCorrelation: boolean
  realTimeAlerts: boolean
  onPremOption: boolean
  apiAccess: string
  setupTime: string
}

const vendors: Vendor[] = [
  {
    id: 'edgeai',
    name: 'EdgeAI Telemetry',
    logo: 'EdgeAI',
    tagline: 'Edge-first AI security telemetry',
    monthlyCost: 367,
    costPerGB: 0.05,
    dataRetention: 'Unlimited summaries',
    deployment: 'Edge + Cloud Hybrid',
    edgeProcessing: true,
    aiCorrelation: true,
    realTimeAlerts: true,
    onPremOption: true,
    apiAccess: 'Full REST + gRPC',
    setupTime: '< 1 hour'
  },
  {
    id: 'splunk',
    name: 'Splunk Enterprise',
    logo: 'Splunk',
    tagline: 'Enterprise data platform',
    monthlyCost: 18000,
    costPerGB: 180,
    dataRetention: 'License dependent',
    deployment: 'Cloud / On-Prem',
    edgeProcessing: false,
    aiCorrelation: true,
    realTimeAlerts: true,
    onPremOption: true,
    apiAccess: 'REST API',
    setupTime: '2-4 weeks'
  },
  {
    id: 'datadog',
    name: 'Datadog',
    logo: 'Datadog',
    tagline: 'Cloud monitoring as a service',
    monthlyCost: 12000,
    costPerGB: 12,
    dataRetention: '15 months',
    deployment: 'Cloud Only',
    edgeProcessing: false,
    aiCorrelation: true,
    realTimeAlerts: true,
    onPremOption: false,
    apiAccess: 'REST API',
    setupTime: '1-2 weeks'
  },
  {
    id: 'elastic',
    name: 'Elastic Security',
    logo: 'Elastic',
    tagline: 'Search-powered security',
    monthlyCost: 8500,
    costPerGB: 8,
    dataRetention: 'License dependent',
    deployment: 'Cloud / On-Prem',
    edgeProcessing: false,
    aiCorrelation: true,
    realTimeAlerts: true,
    onPremOption: true,
    apiAccess: 'REST API',
    setupTime: '1-3 weeks'
  },
  {
    id: 'sentinel',
    name: 'Microsoft Sentinel',
    logo: 'Sentinel',
    tagline: 'Cloud-native SIEM',
    monthlyCost: 9600,
    costPerGB: 4.50,
    dataRetention: '90 days default',
    deployment: 'Azure Cloud',
    edgeProcessing: false,
    aiCorrelation: true,
    realTimeAlerts: true,
    onPremOption: false,
    apiAccess: 'REST API + Graph',
    setupTime: '2-3 weeks'
  }
]

const features = [
  { id: 'edgeProcessing', name: 'Edge Processing', icon: Server, description: 'Process data at the edge before sending to cloud' },
  { id: 'aiCorrelation', name: 'AI Correlation', icon: Activity, description: 'AI-powered incident correlation and detection' },
  { id: 'realTimeAlerts', name: 'Real-time Alerts', icon: Zap, description: 'Instant alerting on security events' },
  { id: 'onPremOption', name: 'On-Premises', icon: Database, description: 'Self-hosted deployment option' },
  { id: 'dataReduction', name: '99%+ Data Reduction', icon: TrendingDown, description: 'Smart aggregation reduces data volume' },
  { id: 'grpcStreaming', name: 'gRPC Streaming', icon: Globe, description: 'High-performance binary protocol' },
  { id: 'threatIntelligence', name: 'Threat Intelligence', icon: Shield, description: 'Integrated threat feeds' },
  { id: 'customML', name: 'Custom ML Models', icon: Cpu, description: 'Train custom machine learning models' },
  { id: 'apiFirst', name: 'API-First Design', icon: Cloud, description: 'Everything accessible via API' },
  { id: 'zeroTrust', name: 'Zero Trust Ready', icon: Lock, description: 'Built for zero trust architectures' },
]

interface ComparisonTableProps {
  selectedVendors: string[]
}

function ComparisonTable({ selectedVendors }: ComparisonTableProps) {
  const selectedVendorData = vendors.filter(v => selectedVendors.includes(v.id))

  return (
    <div className="glass-card rounded-xl overflow-hidden">
      <div className="overflow-x-auto">
        <table className="w-full">
          <thead>
            <tr className="border-b border-border/50">
              <th className="px-4 py-4 text-left text-sm font-medium text-muted-foreground sticky left-0 bg-card/95 backdrop-blur-xl z-10">
                Feature
              </th>
              {selectedVendorData.map(vendor => (
                <th key={vendor.id} className="px-4 py-4 text-center min-w-[140px]">
                  <div className={cn(
                    "text-sm font-bold",
                    vendor.id === 'edgeai' ? "text-primary" : "text-foreground"
                  )}>
                    {vendor.name}
                  </div>
                </th>
              ))}
            </tr>
          </thead>
          <tbody className="divide-y divide-border/50">
            {features.map((feature) => (
              <tr key={feature.id} className="hover:bg-muted/30 transition-colors">
                <td className="px-4 py-3 sticky left-0 bg-card/95 backdrop-blur-xl z-10">
                  <div className="flex items-center gap-2">
                    <feature.icon className="w-4 h-4 text-muted-foreground" />
                    <div>
                      <p className="text-sm font-medium text-foreground">{feature.name}</p>
                      <p className="text-xs text-muted-foreground">{feature.description}</p>
                    </div>
                  </div>
                </td>
                {selectedVendorData.map(vendor => {
                  const value = vendor[feature.id as keyof Vendor]
                  const isEdgeAI = vendor.id === 'edgeai'
                  return (
                    <td key={vendor.id} className="px-4 py-3 text-center">
                      {typeof value === 'boolean' ? (
                        value ? (
                          <div className="inline-flex items-center justify-center w-6 h-6 rounded-full bg-success/20">
                            <Check className="w-4 h-4 text-success" />
                          </div>
                        ) : (
                          <div className="inline-flex items-center justify-center w-6 h-6 rounded-full bg-destructive/20">
                            <X className="w-4 h-4 text-destructive" />
                          </div>
                        )
                      ) : (
                        <span className={cn(
                          "text-sm",
                          isEdgeAI ? "text-primary font-medium" : "text-muted-foreground"
                        )}>
                          {String(value)}
                        </span>
                      )}
                    </td>
                  )
                })}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  )
}

function ROICalculator() {
  const [dailyEvents, setDailyEvents] = useState(100000)
  const [retentionDays, setRetentionDays] = useState(90)
  
  const eventsPerMonth = dailyEvents * 30
  const dataVolumeGB = (eventsPerMonth * 0.00018) // ~180 bytes per event
  
  const costs = {
    edgeai: 367 + (dataVolumeGB * 0.01), // $367 base + minimal storage
    splunk: dataVolumeGB * 180,
    datadog: 1000 + (dataVolumeGB * 12), // $1000 base + per GB
    elastic: 500 + (dataVolumeGB * 8),   // $500 base + per GB
    sentinel: 800 + (dataVolumeGB * 4.50) // $800 base + per GB
  }

  const savings = {
    vsSplunk: costs.splunk - costs.edgeai,
    vsDatadog: costs.datadog - costs.edgeai,
    vsElastic: costs.elastic - costs.edgeai,
    vsSentinel: costs.sentinel - costs.edgeai
  }

  return (
    <div className="glass-card rounded-xl p-6">
      <div className="flex items-center gap-3 mb-6">
        <div className="rounded-lg bg-primary/20 p-2">
          <DollarSign className="w-5 h-5 text-primary" />
        </div>
        <div>
          <h3 className="text-lg font-semibold text-foreground">ROI Calculator</h3>
          <p className="text-sm text-muted-foreground">Calculate your potential savings</p>
        </div>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-6 mb-6">
        <div>
          <label className="text-sm font-medium text-muted-foreground mb-2 block">
            Daily Events: {(dailyEvents).toLocaleString()}
          </label>
          <input
            type="range"
            min="10000"
            max="1000000"
            step="10000"
            value={dailyEvents}
            onChange={(e) => setDailyEvents(Number(e.target.value))}
            className="w-full h-2 bg-muted rounded-lg appearance-none cursor-pointer accent-primary"
          />
          <div className="flex justify-between text-xs text-muted-foreground mt-1">
            <span>10K</span>
            <span>1M</span>
          </div>
        </div>
        <div>
          <label className="text-sm font-medium text-muted-foreground mb-2 block">
            Retention (days): {retentionDays}
          </label>
          <input
            type="range"
            min="30"
            max="365"
            step="30"
            value={retentionDays}
            onChange={(e) => setRetentionDays(Number(e.target.value))}
            className="w-full h-2 bg-muted rounded-lg appearance-none cursor-pointer accent-primary"
          />
          <div className="flex justify-between text-xs text-muted-foreground mt-1">
            <span>30 days</span>
            <span>365 days</span>
          </div>
        </div>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-5 gap-4">
        {Object.entries(costs).map(([vendor, cost]) => {
          const vendorName = vendors.find(v => v.id === vendor)?.name || vendor
          const isEdgeAI = vendor === 'edgeai'
          return (
            <div 
              key={vendor} 
              className={cn(
                "rounded-lg p-4 border",
                isEdgeAI 
                  ? "bg-primary/10 border-primary/30" 
                  : "bg-muted/30 border-border/50"
              )}
            >
              <p className={cn(
                "text-xs font-medium mb-1",
                isEdgeAI ? "text-primary" : "text-muted-foreground"
              )}>
                {vendorName}
              </p>
              <p className={cn(
                "text-xl font-bold",
                isEdgeAI ? "text-primary" : "text-foreground"
              )}>
                ${cost.toLocaleString(undefined, { maximumFractionDigits: 0 })}
              </p>
              <p className="text-xs text-muted-foreground">/month</p>
            </div>
          )
        })}
      </div>

      <div className="mt-6 p-4 rounded-lg bg-success/10 border border-success/30">
        <div className="flex items-center gap-2 mb-2">
          <Award className="w-4 h-4 text-success" />
          <span className="text-sm font-medium text-success">Your Potential Savings with EdgeAI</span>
        </div>
        <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
          <div>
            <p className="text-xs text-muted-foreground">vs Splunk</p>
            <p className="text-lg font-bold text-success">${savings.vsSplunk.toLocaleString(undefined, { maximumFractionDigits: 0 })}/mo</p>
          </div>
          <div>
            <p className="text-xs text-muted-foreground">vs Datadog</p>
            <p className="text-lg font-bold text-success">${savings.vsDatadog.toLocaleString(undefined, { maximumFractionDigits: 0 })}/mo</p>
          </div>
          <div>
            <p className="text-xs text-muted-foreground">vs Elastic</p>
            <p className="text-lg font-bold text-success">${savings.vsElastic.toLocaleString(undefined, { maximumFractionDigits: 0 })}/mo</p>
          </div>
          <div>
            <p className="text-xs text-muted-foreground">vs Sentinel</p>
            <p className="text-lg font-bold text-success">${savings.vsSentinel.toLocaleString(undefined, { maximumFractionDigits: 0 })}/mo</p>
          </div>
        </div>
      </div>
    </div>
  )
}

export default function VendorComparison() {
  const [selectedVendors, setSelectedVendors] = useState(['edgeai', 'splunk', 'datadog', 'elastic'])
  const [showDetails, setShowDetails] = useState<Record<string, boolean>>({})

  const toggleVendor = (vendorId: string) => {
    if (vendorId === 'edgeai') return // Always keep EdgeAI selected
    setSelectedVendors(prev => 
      prev.includes(vendorId) 
        ? prev.filter(v => v !== vendorId)
        : [...prev, vendorId]
    )
  }

  const toggleDetails = (vendorId: string) => {
    setShowDetails(prev => ({
      ...prev,
      [vendorId]: !prev[vendorId]
    }))
  }

  return (
    <div className="space-y-8 p-6">
      {/* Header */}
      <div className="animate-fade-in">
        <div className="flex items-center gap-3 mb-2">
          <div className="rounded-lg bg-primary/20 p-2">
            <Scale className="w-6 h-6 text-primary" />
          </div>
          <h1 className="text-2xl font-bold text-foreground">Vendor Comparison</h1>
        </div>
        <p className="text-sm text-muted-foreground">
          Compare EdgeAI Telemetry with leading SIEM and security platforms
        </p>
      </div>

      {/* Key Metrics */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6">
        <KPICard
          title="Cost vs Splunk"
          value={98}
          suffix="%"
          icon={TrendingDown}
          accentColor="success"
          change={98}
          changeLabel="less expensive"
        />
        <KPICard
          title="Data Reduction"
          value={99.6}
          suffix="%"
          icon={Database}
          accentColor="accent"
          change={50}
          changeLabel="better than competition"
        />
        <KPICard
          title="Setup Time"
          value={1}
          suffix=" hour"
          icon={Zap}
          accentColor="primary"
          change={96}
          changeLabel="faster deployment"
        />
        <KPICard
          title="Edge Processing"
          value={100}
          suffix="%"
          icon={Server}
          accentColor="warning"
          changeLabel="unique capability"
        />
      </div>

      {/* ROI Calculator */}
      <ROICalculator />

      {/* Vendor Selector */}
      <div className="glass-card rounded-xl p-6">
        <h3 className="text-lg font-semibold text-foreground mb-4">Select Vendors to Compare</h3>
        <div className="flex flex-wrap gap-3">
          {vendors.map(vendor => (
            <button
              key={vendor.id}
              onClick={() => toggleVendor(vendor.id)}
              disabled={vendor.id === 'edgeai'}
              className={cn(
                "px-4 py-2 rounded-lg text-sm font-medium transition-all",
                selectedVendors.includes(vendor.id)
                  ? vendor.id === 'edgeai'
                    ? "bg-primary text-primary-foreground"
                    : "bg-accent/20 text-accent border border-accent/30"
                  : "bg-muted/50 text-muted-foreground hover:bg-muted"
              )}
            >
              {vendor.name}
              {vendor.id === 'edgeai' && (
                <span className="ml-2 text-xs opacity-75">(You)</span>
              )}
            </button>
          ))}
        </div>
      </div>

      {/* Vendor Cards */}
      <div className="grid grid-cols-1 lg:grid-cols-2 xl:grid-cols-3 gap-6">
        {vendors.filter(v => selectedVendors.includes(v.id)).map(vendor => {
          const isEdgeAI = vendor.id === 'edgeai'
          const isExpanded = showDetails[vendor.id]
          
          return (
            <div 
              key={vendor.id}
              className={cn(
                "glass-card rounded-xl overflow-hidden transition-all",
                isEdgeAI && "border-primary/40 ring-1 ring-primary/20"
              )}
            >
              <div className={cn(
                "p-5 border-b",
                isEdgeAI 
                  ? "bg-gradient-to-r from-primary/20 to-primary/5 border-primary/20" 
                  : "bg-muted/30 border-border/50"
              )}>
                <div className="flex items-start justify-between">
                  <div>
                    <h3 className={cn(
                      "text-lg font-bold",
                      isEdgeAI ? "text-primary" : "text-foreground"
                    )}>
                      {vendor.name}
                    </h3>
                    <p className="text-sm text-muted-foreground">{vendor.tagline}</p>
                  </div>
                  {isEdgeAI && (
                    <span className="px-2 py-1 rounded-full bg-primary text-primary-foreground text-xs font-medium">
                      You
                    </span>
                  )}
                </div>
              </div>

              <div className="p-5 space-y-4">
                <div className="grid grid-cols-2 gap-4">
                  <div>
                    <p className="text-xs text-muted-foreground">Monthly Cost</p>
                    <p className={cn(
                      "text-2xl font-bold",
                      isEdgeAI ? "text-success" : "text-foreground"
                    )}>
                      ${vendor.monthlyCost.toLocaleString()}
                    </p>
                  </div>
                  <div>
                    <p className="text-xs text-muted-foreground">Per GB</p>
                    <p className="text-lg font-semibold text-foreground">
                      ${vendor.costPerGB}
                    </p>
                  </div>
                </div>

                <div className="space-y-2">
                  <div className="flex justify-between text-sm">
                    <span className="text-muted-foreground">Deployment</span>
                    <span className="text-foreground">{vendor.deployment}</span>
                  </div>
                  <div className="flex justify-between text-sm">
                    <span className="text-muted-foreground">Retention</span>
                    <span className="text-foreground">{vendor.dataRetention}</span>
                  </div>
                  <div className="flex justify-between text-sm">
                    <span className="text-muted-foreground">Setup Time</span>
                    <span className="text-foreground">{vendor.setupTime}</span>
                  </div>
                </div>

                <button
                  onClick={() => toggleDetails(vendor.id)}
                  className="flex items-center gap-2 text-sm text-primary hover:text-primary/80 transition-colors"
                >
                  {isExpanded ? 'Hide Details' : 'Show Details'}
                  {isExpanded ? <ChevronUp className="w-4 h-4" /> : <ChevronDown className="w-4 h-4" />}
                </button>

                {isExpanded && (
                  <div className="pt-4 border-t border-border/50 space-y-2 animate-fade-in">
                    {features.map(feature => {
                      const value = vendor[feature.id as keyof Vendor]
                      return (
                        <div key={feature.id} className="flex items-center justify-between">
                          <span className="text-sm text-muted-foreground">{feature.name}</span>
                          {typeof value === 'boolean' ? (
                            value ? (
                              <Check className="w-4 h-4 text-success" />
                            ) : (
                              <X className="w-4 h-4 text-destructive" />
                            )
                          ) : (
                            <HelpCircle className="w-4 h-4 text-muted-foreground" />
                          )}
                        </div>
                      )
                    })}
                  </div>
                )}
              </div>
            </div>
          )
        })}
      </div>

      {/* Detailed Comparison Table */}
      <div className="space-y-4">
        <h2 className="text-lg font-semibold text-foreground">Detailed Feature Comparison</h2>
        <ComparisonTable selectedVendors={selectedVendors} />
      </div>

      {/* Bottom CTA */}
      <div className="glass-card rounded-xl p-6 bg-gradient-to-r from-primary/10 via-accent/5 to-success/10">
        <div className="flex flex-col md:flex-row items-center justify-between gap-4">
          <div>
            <h3 className="text-lg font-semibold text-foreground">Ready to switch?</h3>
            <p className="text-sm text-muted-foreground">
              Start your free trial and see the difference edge-first security makes.
            </p>
          </div>
          <div className="flex gap-3">
            <button className="px-6 py-2.5 rounded-lg bg-primary text-primary-foreground font-medium hover:bg-primary/90 transition-colors">
              Start Free Trial
            </button>
            <button className="px-6 py-2.5 rounded-lg border border-border bg-background/50 text-foreground font-medium hover:bg-muted transition-colors">
              Schedule Demo
            </button>
          </div>
        </div>
      </div>
    </div>
  )
}

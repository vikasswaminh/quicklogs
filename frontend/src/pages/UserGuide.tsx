import { useState } from 'react'
import { 
  BookOpen, 
  Play,
  Settings,
  Shield,
  AlertTriangle,
  Activity,
  Server,
  Database,
  Code,
  Terminal,
  ChevronRight,
  ChevronDown,
  Copy,
  Check,
  Lightbulb,
  ExternalLink,
  HelpCircle,
  FileText,
  Video,
  Mail,
  MessageCircle
} from 'lucide-react'
import { cn } from '@/lib/utils'

interface GuideSection {
  id: string
  title: string
  icon: React.ElementType
  description: string
  articles: GuideArticle[]
}

interface GuideArticle {
  id: string
  title: string
  content: React.ReactNode
  codeBlocks?: { language: string; code: string }[]
  tips?: string[]
}

const guideSections: GuideSection[] = [
  {
    id: 'getting-started',
    title: 'Getting Started',
    icon: Play,
    description: 'Quick start guide for new users',
    articles: [
      {
        id: 'overview',
        title: 'Platform Overview',
        content: (
          <div className="space-y-4">
            <p>
              EdgeAI Telemetry is an edge-first security monitoring platform that processes data 
              locally before sending compressed summaries to the cloud. This approach achieves 
              <strong> 99% data reduction</strong> and <strong>98% cost savings</strong> compared to traditional SIEM solutions.
            </p>
            <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
              <div className="glass-card rounded-lg p-4">
                <Server className="w-8 h-8 text-primary mb-2" />
                <h4 className="font-semibold text-foreground mb-1">Edge Agent</h4>
                <p className="text-sm text-muted-foreground">
                  Deploy lightweight Rust agents that aggregate events locally using 60-second windows.
                </p>
              </div>
              <div className="glass-card rounded-lg p-4">
                <Activity className="w-8 h-8 text-accent mb-2" />
                <h4 className="font-semibold text-foreground mb-1">Cloud Server</h4>
                <p className="text-sm text-muted-foreground">
                  Receive summaries via gRPC and correlate incidents using AI/ML models.
                </p>
              </div>
              <div className="glass-card rounded-lg p-4">
                <Shield className="w-8 h-8 text-success mb-2" />
                <h4 className="font-semibold text-foreground mb-1">Dashboard</h4>
                <p className="text-sm text-muted-foreground">
                  Visualize security metrics, incidents, and telemetry in real-time.
                </p>
              </div>
            </div>
          </div>
        ),
        tips: [
          'Edge agents work offline and queue data during network interruptions',
          'All data is compressed using zstd before transmission',
          'The platform supports both cloud and on-premises deployments'
        ]
      },
      {
        id: 'first-login',
        title: 'First Login & Setup',
        content: (
          <div className="space-y-4">
            <p>
              After deployment, access the dashboard at <code className="bg-muted px-1.5 py-0.5 rounded">http://your-server:3000</code>.
              Default admin credentials are provided during installation.
            </p>
            <ol className="list-decimal list-inside space-y-2 text-muted-foreground">
              <li>Log in with your admin credentials</li>
              <li>Change the default password immediately</li>
              <li>Configure your first edge agent</li>
              <li>Verify data flow in the dashboard</li>
            </ol>
          </div>
        ),
        codeBlocks: [
          {
            language: 'bash',
            code: '# Check edge agent status
curl http://edge-agent:8080/health

# Verify cloud server API
curl http://cloud-server:3000/api/health'
          }
        ]
      }
    ]
  },
  {
    id: 'deployment',
    title: 'Deployment',
    icon: Server,
    description: 'Install and configure edge agents and cloud server',
    articles: [
      {
        id: 'edge-agent-install',
        title: 'Installing Edge Agents',
        content: (
          <div className="space-y-4">
            <p>
              Edge agents are lightweight Rust binaries that run on your infrastructure.
              They collect, aggregate, and compress telemetry data before sending to the cloud.
            </p>
            <h4 className="font-semibold text-foreground">System Requirements</h4>
            <ul className="list-disc list-inside space-y-1 text-muted-foreground">
              <li>Linux kernel 5.0+ or Windows Server 2019+</li>
              <li>512MB RAM minimum (2GB recommended)</li>
              <li>1 vCPU minimum</li>
              <li>Network access to cloud server on port 50051 (gRPC)</li>
            </ul>
          </div>
        ),
        codeBlocks: [
          {
            language: 'bash',
            code: '# Download and install edge agent
curl -sSL https://get.edgeai.io/install.sh | bash

# Or use Docker
docker run -d \\
  --name edgeai-agent \\
  -e CLOUD_SERVER=your-cloud-server:50051 \\
  -e AGENT_ID=$(hostname) \\
  -v /var/log:/logs:ro \\
  edgeai/edge-agent:latest'
          },
          {
            language: 'yaml',
            code: '# docker-compose.yml
version: '3.8'
services:
  edge-agent:
    image: edgeai/edge-agent:latest
    environment:
      - CLOUD_SERVER=cloud-server:50051
      - AGENT_ID=${HOSTNAME}
      - AGGREGATION_WINDOW_SECS=60
      - ZSTD_COMPRESSION_LEVEL=3
    volumes:
      - /var/log:/logs:ro
      - /var/run/docker.sock:/var/run/docker.sock:ro
    restart: unless-stopped'
          }
        ],
        tips: [
          'Use environment variables for all configuration',
          'Mount log directories as read-only for security',
          'Set unique AGENT_ID for each deployment'
        ]
      },
      {
        id: 'cloud-server-setup',
        title: 'Cloud Server Setup',
        content: (
          <div className="space-y-4">
            <p>
              The cloud server receives aggregated summaries from edge agents, 
              stores them in PostgreSQL, and runs AI correlation to detect incidents.
            </p>
          </div>
        ),
        codeBlocks: [
          {
            language: 'bash',
            code: '# Environment variables for cloud server
export DATABASE_URL="postgres://user:pass@localhost/edgeai"
export GRPC_PORT=50051
export HTTP_PORT=3000
export JWT_SECRET="your-secret-key"
export AI_CORRELATION_ENABLED=true

# Start the server
./cloud-server'
          }
        ]
      }
    ]
  },
  {
    id: 'configuration',
    title: 'Configuration',
    icon: Settings,
    description: 'Customize aggregation, alerting, and correlation settings',
    articles: [
      {
        id: 'aggregation-config',
        title: 'Aggregation Settings',
        content: (
          <div className="space-y-4">
            <p>
              Edge agents aggregate events into time windows to reduce data volume. 
              You can customize window size, compression, and field selection.
            </p>
          </div>
        ),
        codeBlocks: [
          {
            language: 'json',
            code: '{
  "aggregation": {
    "window_seconds": 60,
    "max_events_per_window": 10000,
    "compression": {
      "algorithm": "zstd",
      "level": 3
    },
    "fields": {
      "identity": ["user_id", "ip_address", "service_name"],
      "metrics": ["count", "latency", "error_rate"],
      "dimensions": ["region", "environment"]
    }
  }
}'
          }
        ],
        tips: [
          'Smaller windows = more real-time but higher bandwidth',
          'Level 3 compression offers best speed/compression ratio',
          'Include only necessary dimensions to reduce summary size'
        ]
      },
      {
        id: 'alerting-rules',
        title: 'Alerting Rules',
        content: (
          <div className="space-y-4">
            <p>
              Configure thresholds and conditions for automatic alerts. 
              Alerts can be sent via email, Slack, webhook, or PagerDuty.
            </p>
          </div>
        ),
        codeBlocks: [
          {
            language: 'yaml',
            code: 'alerts:
  - name: high_error_rate
    condition: "error_rate > 0.05"
    duration: "5m"
    severity: warning
    channels: [slack, email]
    
  - name: anomaly_detected
    condition: "baseline_score > 0.8"
    duration: "0s"  # immediate
    severity: critical
    channels: [pagerduty, slack]
    
  - name: agent_offline
    condition: "last_seen > 300"
    duration: "0s"
    severity: critical
    channels: [email]'
          }
        ]
      }
    ]
  },
  {
    id: 'incident-response',
    title: 'Incident Response',
    icon: AlertTriangle,
    description: 'Handle security incidents and investigations',
    articles: [
      {
        id: 'incident-lifecycle',
        title: 'Incident Lifecycle',
        content: (
          <div className="space-y-4">
            <p>
              Incidents progress through several states: <strong>Open</strong> → <strong>Investigating</strong> → 
              <strong> Contained</strong> → <strong>Resolved</strong> → <strong>Closed</strong>.
            </p>
            <div className="flex items-center gap-2 text-sm">
              <span className="px-2 py-1 rounded bg-destructive/20 text-destructive">Open</span>
              <ChevronRight className="w-4 h-4 text-muted-foreground" />
              <span className="px-2 py-1 rounded bg-warning/20 text-warning">Investigating</span>
              <ChevronRight className="w-4 h-4 text-muted-foreground" />
              <span className="px-2 py-1 rounded bg-accent/20 text-accent">Contained</span>
              <ChevronRight className="w-4 h-4 text-muted-foreground" />
              <span className="px-2 py-1 rounded bg-success/20 text-success">Resolved</span>
              <ChevronRight className="w-4 h-4 text-muted-foreground" />
              <span className="px-2 py-1 rounded bg-muted text-muted-foreground">Closed</span>
            </div>
          </div>
        )
      },
      {
        id: 'risk-scoring',
        title: 'Understanding Risk Scores',
        content: (
          <div className="space-y-4">
            <p>
              Risk scores (0-100) indicate the severity of potential security issues. 
              Scores are calculated using baseline deviation, threat intelligence, and correlation patterns.
            </p>
            <div className="grid grid-cols-3 gap-4">
              <div className="glass-card rounded-lg p-4 border-l-4 border-success">
                <p className="text-lg font-bold text-success">0-39</p>
                <p className="text-sm text-muted-foreground">Low Risk</p>
                <p className="text-xs text-muted-foreground mt-1">Normal behavior</p>
              </div>
              <div className="glass-card rounded-lg p-4 border-l-4 border-warning">
                <p className="text-lg font-bold text-warning">40-69</p>
                <p className="text-sm text-muted-foreground">Medium Risk</p>
                <p className="text-xs text-muted-foreground mt-1">Unusual activity</p>
              </div>
              <div className="glass-card rounded-lg p-4 border-l-4 border-destructive">
                <p className="text-lg font-bold text-destructive">70-100</p>
                <p className="text-sm text-muted-foreground">High Risk</p>
                <p className="text-xs text-muted-foreground mt-1">Immediate attention</p>
              </div>
            </div>
          </div>
        )
      }
    ]
  },
  {
    id: 'api',
    title: 'API Reference',
    icon: Code,
    description: 'REST and gRPC API documentation',
    articles: [
      {
        id: 'rest-api',
        title: 'REST API',
        content: (
          <div className="space-y-4">
            <p>
              The REST API provides access to all dashboard data and management functions.
              Base URL: <code className="bg-muted px-1.5 py-0.5 rounded">/api/v1</code>
            </p>
          </div>
        ),
        codeBlocks: [
          {
            language: 'bash',
            code: '# Authentication
export TOKEN=$(curl -s -X POST /api/v1/auth/login \\
  -H "Content-Type: application/json" \\
  -d '{"email":"admin@example.com","password":"***"}' \\
  | jq -r '.data.token')

# Get dashboard metrics
curl /api/v1/dashboard/metrics \\
  -H "Authorization: Bearer $TOKEN"

# List incidents
curl "/api/v1/incidents?status=open&limit=10" \\
  -H "Authorization: Bearer $TOKEN"

# Get summaries for an identity
curl "/api/v1/summaries?identity=user123" \\
  -H "Authorization: Bearer $TOKEN"'
          },
          {
            language: 'javascript',
            code: '// JavaScript/TypeScript SDK example
import { EdgeAIClient } from '@edgeai/sdk';

const client = new EdgeAIClient({
  baseURL: 'https://your-server.com/api/v1',
  token: process.env.EDGEAI_TOKEN
});

// Get real-time metrics
const metrics = await client.dashboard.getMetrics();

// Query incidents
const incidents = await client.incidents.list({
  status: 'open',
  riskScoreMin: 70
});

// Subscribe to real-time updates
client.websocket.connect((event) => {
  console.log('New incident:', event);
});'
          }
        ]
      },
      {
        id: 'grpc-api',
        title: 'gRPC Streaming',
        content: (
          <div className="space-y-4">
            <p>
              gRPC provides high-performance streaming for real-time data ingestion from edge agents.
            </p>
          </div>
        ),
        codeBlocks: [
          {
            language: 'protobuf',
            code: 'syntax = "proto3";
package edgeai.telemetry;

service TelemetryService {
  rpc StreamSummaries(stream Summary) returns (Ack);
  rpc GetBaseline(Identity) returns (Baseline);
}

message Summary {
  string identity = 1;
  string event_type = 2;
  uint64 count = 3;
  double baseline_score = 4;
  bytes compressed_payload = 5;
  int64 timestamp = 6;
}'
          }
        ]
      }
    ]
  }
]

function CodeBlock({ language, code }: { language: string; code: string }) {
  const [copied, setCopied] = useState(false)

  const handleCopy = () => {
    navigator.clipboard.writeText(code)
    setCopied(true)
    setTimeout(() => setCopied(false), 2000)
  }

  return (
    <div className="relative group">
      <div className="flex items-center justify-between px-3 py-2 bg-muted/80 rounded-t-lg border-b border-border/50">
        <span className="text-xs font-mono text-muted-foreground">{language}</span>
        <button
          onClick={handleCopy}
          className="flex items-center gap-1 text-xs text-muted-foreground hover:text-foreground transition-colors"
        >
          {copied ? <Check className="w-3 h-3" /> : <Copy className="w-3 h-3" />}
          {copied ? 'Copied!' : 'Copy'}
        </button>
      </div>
      <pre className="p-4 bg-muted/50 rounded-b-lg overflow-x-auto">
        <code className="text-sm font-mono text-foreground">{code}</code>
      </pre>
    </div>
  )
}

export default function UserGuide() {
  const [activeSection, setActiveSection] = useState('getting-started')
  const [activeArticle, setActiveArticle] = useState('overview')
  const [expandedSections, setExpandedSections] = useState<Record<string, boolean>>({
    'getting-started': true
  })

  const currentSection = guideSections.find(s => s.id === activeSection)
  const currentArticle = currentSection?.articles.find(a => a.id === activeArticle)

  const toggleSection = (sectionId: string) => {
    setExpandedSections(prev => ({
      ...prev,
      [sectionId]: !prev[sectionId]
    }))
  }

  return (
    <div className="flex h-[calc(100vh-2rem)]">
      {/* Sidebar Navigation */}
      <aside className="w-72 border-r border-border/50 overflow-y-auto bg-sidebar/30">
        <div className="p-4">
          <div className="flex items-center gap-2 mb-6">
            <BookOpen className="w-5 h-5 text-primary" />
            <h2 className="font-semibold text-foreground">Documentation</h2>
          </div>

          <nav className="space-y-1">
            {guideSections.map(section => {
              const Icon = section.icon
              const isExpanded = expandedSections[section.id]
              const isActive = activeSection === section.id

              return (
                <div key={section.id}>
                  <button
                    onClick={() => {
                      setActiveSection(section.id)
                      toggleSection(section.id)
                    }}
                    className={cn(
                      "w-full flex items-center gap-2 px-3 py-2 rounded-lg text-sm font-medium transition-all",
                      isActive
                        ? "bg-primary/20 text-primary"
                        : "text-sidebar-foreground hover:bg-sidebar-accent"
                    )}
                  >
                    <Icon className="w-4 h-4" />
                    <span className="flex-1 text-left">{section.title}</span>
                    {isExpanded ? (
                      <ChevronDown className="w-3 h-3" />
                    ) : (
                      <ChevronRight className="w-3 h-3" />
                    )}
                  </button>

                  {isExpanded && (
                    <div className="ml-6 mt-1 space-y-0.5">
                      {section.articles.map(article => (
                        <button
                          key={article.id}
                          onClick={() => setActiveArticle(article.id)}
                          className={cn(
                            "w-full text-left px-3 py-1.5 rounded text-sm transition-colors",
                            activeArticle === article.id && activeSection === section.id
                              ? "text-primary font-medium"
                              : "text-muted-foreground hover:text-foreground"
                          )}
                        >
                          {article.title}
                        </button>
                      ))}
                    </div>
                  )}
                </div>
              )
            })}
          </nav>

          {/* Support Links */}
          <div className="mt-8 pt-6 border-t border-border/50">
            <p className="text-xs font-medium text-muted-foreground mb-3">Need Help?</p>
            <div className="space-y-1">
              <a href="#" className="flex items-center gap-2 px-3 py-2 text-sm text-muted-foreground hover:text-foreground transition-colors">
                <Video className="w-4 h-4" />
                Video Tutorials
              </a>
              <a href="#" className="flex items-center gap-2 px-3 py-2 text-sm text-muted-foreground hover:text-foreground transition-colors">
                <MessageCircle className="w-4 h-4" />
                Community Forum
              </a>
              <a href="#" className="flex items-center gap-2 px-3 py-2 text-sm text-muted-foreground hover:text-foreground transition-colors">
                <Mail className="w-4 h-4" />
                Contact Support
              </a>
            </div>
          </div>
        </div>
      </aside>

      {/* Main Content */}
      <main className="flex-1 overflow-y-auto p-8">
        {currentArticle ? (
          <article className="max-w-3xl animate-fade-in">
            {/* Breadcrumb */}
            <div className="flex items-center gap-2 text-sm text-muted-foreground mb-4">
              <span>{currentSection?.title}</span>
              <ChevronRight className="w-3 h-3" />
              <span className="text-foreground">{currentArticle.title}</span>
            </div>

            {/* Title */}
            <h1 className="text-3xl font-bold text-foreground mb-4">
              {currentArticle.title}
            </h1>

            {/* Tips */}
            {currentArticle.tips && (
              <div className="mb-6 p-4 rounded-lg bg-primary/10 border border-primary/20">
                <div className="flex items-center gap-2 mb-2">
                  <Lightbulb className="w-4 h-4 text-primary" />
                  <span className="text-sm font-medium text-primary">Pro Tips</span>
                </div>
                <ul className="space-y-1">
                  {currentArticle.tips.map((tip, i) => (
                    <li key={i} className="text-sm text-muted-foreground flex items-start gap-2">
                      <span className="text-primary">•</span>
                      {tip}
                    </li>
                  ))}
                </ul>
              </div>
            )}

            {/* Content */}
            <div className="prose prose-invert max-w-none">
              {currentArticle.content}
            </div>

            {/* Code Blocks */}
            {currentArticle.codeBlocks && (
              <div className="mt-6 space-y-4">
                {currentArticle.codeBlocks.map((block, i) => (
                  <CodeBlock key={i} language={block.language} code={block.code} />
                ))}
              </div>
            )}

            {/* Navigation Footer */}
            <div className="mt-12 pt-6 border-t border-border/50 flex justify-between">
              <button 
                className="text-sm text-muted-foreground hover:text-foreground transition-colors"
                onClick={() => {
                  const currentIndex = currentSection?.articles.findIndex(a => a.id === activeArticle) || 0
                  if (currentIndex > 0 && currentSection) {
                    setActiveArticle(currentSection.articles[currentIndex - 1].id)
                  }
                }}
              >
                ← Previous
              </button>
              <button 
                className="text-sm text-primary hover:text-primary/80 transition-colors"
                onClick={() => {
                  const currentIndex = currentSection?.articles.findIndex(a => a.id === activeArticle) || 0
                  if (currentSection && currentIndex < currentSection.articles.length - 1) {
                    setActiveArticle(currentSection.articles[currentIndex + 1].id)
                  }
                }}
              >
                Next →
              </button>
            </div>
          </article>
        ) : (
          <div className="flex flex-col items-center justify-center h-full text-center">
            <HelpCircle className="w-16 h-16 text-muted-foreground mb-4" />
            <h2 className="text-xl font-semibold text-foreground mb-2">Select a topic</h2>
            <p className="text-muted-foreground max-w-sm">
              Choose a section from the sidebar to view documentation and guides.
            </p>
          </div>
        )}
      </main>
    </div>
  )
}

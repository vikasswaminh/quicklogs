export const kpiData = {
  monthlySpend: 48000,
  projectedSavings: 14500,
  efficiencyScore: 67,
  inactiveRules: 23,
};

export const spendTrendData = [
  { month: "Sep", spend: 42000, optimized: 38000 },
  { month: "Oct", spend: 44500, optimized: 39000 },
  { month: "Nov", spend: 45200, optimized: 38500 },
  { month: "Dec", spend: 46800, optimized: 37000 },
  { month: "Jan", spend: 47500, optimized: 36500 },
  { month: "Feb", spend: 48000, optimized: 33500 },
];

export const expensiveSourcesData = [
  { source: "Windows Event Logs", cost: 12400 },
  { source: "Firewall Logs", cost: 9800 },
  { source: "DNS Query Logs", cost: 7200 },
  { source: "Cloud Trail", cost: 6100 },
  { source: "Endpoint Telemetry", cost: 5300 },
  { source: "Email Gateway", cost: 3800 },
  { source: "Auth Logs", cost: 3400 },
];

export const lowValueSources = [
  { name: "Debug Syslogs", cost: 2400, detectionPct: 0.3, recommendation: "Archive to cold storage" },
  { name: "Health Check Logs", cost: 1800, detectionPct: 0.0, recommendation: "Disable ingestion" },
  { name: "DNS PTR Lookups", cost: 3100, detectionPct: 0.8, recommendation: "Reduce retention to 7 days" },
  { name: "Print Server Logs", cost: 950, detectionPct: 0.0, recommendation: "Disable ingestion" },
  { name: "DHCP Lease Logs", cost: 1200, detectionPct: 0.2, recommendation: "Archive to cold storage" },
  { name: "Backup Job Logs", cost: 780, detectionPct: 0.1, recommendation: "Reduce retention to 3 days" },
];

export const logSourceAnalysisData = [
  { source: "Windows Event Logs", volume: 842, cost: 12400, alerts: 1247, tpRate: 34, aiScore: 72, suggestion: "Optimize event IDs" },
  { source: "Firewall Logs", volume: 623, cost: 9800, alerts: 892, tpRate: 28, aiScore: 61, suggestion: "Filter noise events" },
  { source: "DNS Query Logs", volume: 510, cost: 7200, alerts: 156, tpRate: 12, aiScore: 38, suggestion: "Reduce to threat-only" },
  { source: "Cloud Trail", volume: 401, cost: 6100, alerts: 534, tpRate: 45, aiScore: 82, suggestion: "Keep — high value" },
  { source: "Endpoint Telemetry", volume: 380, cost: 5300, alerts: 2103, tpRate: 19, aiScore: 55, suggestion: "Tune noisy processes" },
  { source: "Email Gateway", volume: 245, cost: 3800, alerts: 312, tpRate: 52, aiScore: 88, suggestion: "Keep — high value" },
  { source: "Auth Logs", volume: 220, cost: 3400, alerts: 678, tpRate: 41, aiScore: 79, suggestion: "Keep — high value" },
  { source: "Debug Syslogs", volume: 180, cost: 2400, alerts: 3, tpRate: 0, aiScore: 5, suggestion: "Disable ingestion" },
  { source: "Health Check Logs", volume: 140, cost: 1800, alerts: 0, tpRate: 0, aiScore: 0, suggestion: "Disable ingestion" },
  { source: "DNS PTR Lookups", volume: 195, cost: 3100, alerts: 12, tpRate: 8, aiScore: 12, suggestion: "Reduce retention" },
];

export const rulePerformanceData = [
  { name: "Brute Force Detection", alerts: 1892, tp: 234, fp: 1658, costImpact: 4200, action: "Tune threshold" },
  { name: "Lateral Movement", alerts: 342, tp: 289, tp_pct: 84, fp: 53, costImpact: 1200, action: "Keep — high value" },
  { name: "DNS Tunneling", alerts: 56, tp: 48, fp: 8, costImpact: 800, action: "Keep — high value" },
  { name: "Suspicious PowerShell", alerts: 3421, tp: 45, fp: 3376, costImpact: 6800, action: "Rewrite rule logic" },
  { name: "Failed Login Burst", alerts: 12045, tp: 12, fp: 12033, costImpact: 8900, action: "Disable or rewrite" },
  { name: "Anomalous Data Transfer", alerts: 89, tp: 72, fp: 17, costImpact: 950, action: "Keep — high value" },
  { name: "Deprecated TLS Usage", alerts: 0, tp: 0, fp: 0, costImpact: 0, action: "Remove — dead rule" },
  { name: "Legacy Port Scan", alerts: 0, tp: 0, fp: 0, costImpact: 0, action: "Remove — dead rule" },
];

export const integrationProviders = [
  { name: "Splunk", status: "connected" as const, logo: "S", color: "hsl(142, 71%, 45%)" },
  { name: "Microsoft Sentinel", status: "available" as const, logo: "MS", color: "hsl(207, 90%, 54%)" },
  { name: "Elastic", status: "available" as const, logo: "E", color: "hsl(38, 92%, 50%)" },
  { name: "Datadog", status: "available" as const, logo: "D", color: "hsl(270, 60%, 55%)" },
];

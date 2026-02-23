import { supabase } from "@/integrations/supabase/client";

export async function seedUserData(userId: string) {
  const { data: existing } = await supabase
    .from("telemetry_sources")
    .select("id")
    .eq("user_id", userId)
    .limit(1);

  if (existing && existing.length > 0) return false;

  const sources = [
    { user_id: userId, name: "Windows Event Logs", volume_gb: 842, monthly_cost: 12400, alerts_generated: 1247, true_positive_rate: 34, ai_value_score: 72, optimization_suggestion: "Optimize event IDs", detection_contribution_pct: 25.8, is_active: true },
    { user_id: userId, name: "Firewall Logs", volume_gb: 623, monthly_cost: 9800, alerts_generated: 892, true_positive_rate: 28, ai_value_score: 61, optimization_suggestion: "Filter noise events", detection_contribution_pct: 18.5, is_active: true },
    { user_id: userId, name: "DNS Query Logs", volume_gb: 510, monthly_cost: 7200, alerts_generated: 156, true_positive_rate: 12, ai_value_score: 38, optimization_suggestion: "Reduce to threat-only", detection_contribution_pct: 3.2, is_active: true },
    { user_id: userId, name: "Cloud Trail", volume_gb: 401, monthly_cost: 6100, alerts_generated: 534, true_positive_rate: 45, ai_value_score: 82, optimization_suggestion: "Keep — high value", detection_contribution_pct: 22.1, is_active: true },
    { user_id: userId, name: "Endpoint Telemetry", volume_gb: 380, monthly_cost: 5300, alerts_generated: 2103, true_positive_rate: 19, ai_value_score: 55, optimization_suggestion: "Tune noisy processes", detection_contribution_pct: 12.4, is_active: true },
    { user_id: userId, name: "Email Gateway", volume_gb: 245, monthly_cost: 3800, alerts_generated: 312, true_positive_rate: 52, ai_value_score: 88, optimization_suggestion: "Keep — high value", detection_contribution_pct: 8.9, is_active: true },
    { user_id: userId, name: "Auth Logs", volume_gb: 220, monthly_cost: 3400, alerts_generated: 678, true_positive_rate: 41, ai_value_score: 79, optimization_suggestion: "Keep — high value", detection_contribution_pct: 7.2, is_active: true },
    { user_id: userId, name: "Debug Syslogs", volume_gb: 180, monthly_cost: 2400, alerts_generated: 3, true_positive_rate: 0, ai_value_score: 5, optimization_suggestion: "Disable ingestion", detection_contribution_pct: 0.3, is_active: false },
    { user_id: userId, name: "Health Check Logs", volume_gb: 140, monthly_cost: 1800, alerts_generated: 0, true_positive_rate: 0, ai_value_score: 0, optimization_suggestion: "Disable ingestion", detection_contribution_pct: 0.0, is_active: false },
    { user_id: userId, name: "DNS PTR Lookups", volume_gb: 195, monthly_cost: 3100, alerts_generated: 12, true_positive_rate: 8, ai_value_score: 12, optimization_suggestion: "Reduce retention", detection_contribution_pct: 0.8, is_active: true },
    { user_id: userId, name: "Print Server Logs", volume_gb: 60, monthly_cost: 950, alerts_generated: 0, true_positive_rate: 0, ai_value_score: 0, optimization_suggestion: "Disable ingestion", detection_contribution_pct: 0.0, is_active: false },
    { user_id: userId, name: "DHCP Lease Logs", volume_gb: 85, monthly_cost: 1200, alerts_generated: 2, true_positive_rate: 0, ai_value_score: 3, optimization_suggestion: "Archive to cold storage", detection_contribution_pct: 0.2, is_active: false },
    { user_id: userId, name: "Backup Job Logs", volume_gb: 50, monthly_cost: 780, alerts_generated: 1, true_positive_rate: 0, ai_value_score: 2, optimization_suggestion: "Reduce retention to 3 days", detection_contribution_pct: 0.1, is_active: false },
    { user_id: userId, name: "VPN Connection Logs", volume_gb: 310, monthly_cost: 4200, alerts_generated: 423, true_positive_rate: 37, ai_value_score: 70, optimization_suggestion: "Keep — moderate value", detection_contribution_pct: 6.8, is_active: true },
    { user_id: userId, name: "WAF Logs", volume_gb: 275, monthly_cost: 3900, alerts_generated: 1891, true_positive_rate: 22, ai_value_score: 58, optimization_suggestion: "Tune WAF rules", detection_contribution_pct: 5.1, is_active: true },
    { user_id: userId, name: "Container Runtime Logs", volume_gb: 420, monthly_cost: 5800, alerts_generated: 267, true_positive_rate: 31, ai_value_score: 64, optimization_suggestion: "Filter health probes", detection_contribution_pct: 4.3, is_active: true },
  ];

  await supabase.from("telemetry_sources").insert(sources);

  const rules = [
    { user_id: userId, name: "Brute Force Detection", alerts_triggered: 1892, true_positives: 234, false_positives: 1658, cost_impact: 4200, ai_optimization_action: "Tune threshold", status: "active" },
    { user_id: userId, name: "Lateral Movement", alerts_triggered: 342, true_positives: 289, false_positives: 53, cost_impact: 1200, ai_optimization_action: "Keep — high value", status: "active" },
    { user_id: userId, name: "DNS Tunneling", alerts_triggered: 56, true_positives: 48, false_positives: 8, cost_impact: 800, ai_optimization_action: "Keep — high value", status: "active" },
    { user_id: userId, name: "Suspicious PowerShell", alerts_triggered: 3421, true_positives: 45, false_positives: 3376, cost_impact: 6800, ai_optimization_action: "Rewrite rule logic", status: "active" },
    { user_id: userId, name: "Failed Login Burst", alerts_triggered: 12045, true_positives: 12, false_positives: 12033, cost_impact: 8900, ai_optimization_action: "Disable or rewrite", status: "active" },
    { user_id: userId, name: "Anomalous Data Transfer", alerts_triggered: 89, true_positives: 72, false_positives: 17, cost_impact: 950, ai_optimization_action: "Keep — high value", status: "active" },
    { user_id: userId, name: "Deprecated TLS Usage", alerts_triggered: 0, true_positives: 0, false_positives: 0, cost_impact: 0, ai_optimization_action: "Remove — dead rule", status: "inactive" },
    { user_id: userId, name: "Legacy Port Scan", alerts_triggered: 0, true_positives: 0, false_positives: 0, cost_impact: 0, ai_optimization_action: "Remove — dead rule", status: "inactive" },
    { user_id: userId, name: "Credential Dumping", alerts_triggered: 178, true_positives: 145, false_positives: 33, cost_impact: 1800, ai_optimization_action: "Keep — high value", status: "active" },
    { user_id: userId, name: "Unusual Service Account Activity", alerts_triggered: 567, true_positives: 89, false_positives: 478, cost_impact: 3200, ai_optimization_action: "Tune baseline", status: "active" },
    { user_id: userId, name: "Phishing URL Click", alerts_triggered: 234, true_positives: 198, false_positives: 36, cost_impact: 1500, ai_optimization_action: "Keep — high value", status: "active" },
    { user_id: userId, name: "Obsolete Firewall Rule", alerts_triggered: 0, true_positives: 0, false_positives: 0, cost_impact: 0, ai_optimization_action: "Remove — dead rule", status: "inactive" },
  ];

  await supabase.from("detection_rules").insert(rules);

  const spendHistory = [
    { user_id: userId, month: "2025-09", spend: 42000, optimized_spend: 38000 },
    { user_id: userId, month: "2025-10", spend: 44500, optimized_spend: 39000 },
    { user_id: userId, month: "2025-11", spend: 45200, optimized_spend: 38500 },
    { user_id: userId, month: "2025-12", spend: 46800, optimized_spend: 37000 },
    { user_id: userId, month: "2026-01", spend: 47500, optimized_spend: 36500 },
    { user_id: userId, month: "2026-02", spend: 48000, optimized_spend: 33500 },
  ];

  await supabase.from("spend_history").insert(spendHistory);

  return true; // seeded
}

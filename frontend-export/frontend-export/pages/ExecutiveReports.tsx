import { DashboardLayout } from "@/components/layout/DashboardLayout";
import { useAuth } from "@/hooks/use-auth";
import { useTelemetrySources, useDetectionRules } from "@/hooks/use-data";
import { motion } from "framer-motion";
import { FileText, Calendar } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useToast } from "@/hooks/use-toast";
import {
  PieChart,
  Pie,
  Cell,
  ResponsiveContainer,
  Tooltip,
} from "recharts";

const ExecutiveReports = () => {
  const { user } = useAuth();
  const { data: sources, isLoading: sourcesLoading } = useTelemetrySources(user?.id);
  const { data: rules, isLoading: rulesLoading } = useDetectionRules(user?.id);
  const { toast } = useToast();

  const isLoading = sourcesLoading || rulesLoading;

  const totalSpend = sources?.reduce((s, src) => s + Number(src.monthly_cost), 0) ?? 0;
  const lowValue = (sources ?? []).filter((s) => s.ai_value_score < 30);
  const optimizable = lowValue.reduce((s, src) => s + Number(src.monthly_cost), 0);
  const underReview = (sources ?? []).filter((s) => s.ai_value_score >= 30 && s.ai_value_score < 60).reduce((s, src) => s + Number(src.monthly_cost), 0);
  const essential = totalSpend - optimizable - underReview;
  const inactiveRules = rules?.filter((r) => r.status === "inactive").length ?? 0;
  const lowValueCount = lowValue.length;

  const costBreakdown = [
    { name: "Optimizable", value: optimizable, color: "hsl(188, 85%, 53%)" },
    { name: "Essential", value: essential, color: "hsl(243, 75%, 59%)" },
    { name: "Under Review", value: underReview, color: "hsl(38, 92%, 50%)" },
  ];

  const pctReduction = totalSpend > 0 ? ((optimizable / totalSpend) * 100).toFixed(1) : "0";

  const handleComingSoon = (feature: string) => {
    toast({ title: `${feature}`, description: "This feature is coming soon." });
  };

  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
          <div>
            <h1 className="text-2xl font-bold text-foreground">Executive Reports</h1>
            <p className="text-sm text-muted-foreground">Auto-generated insights for leadership review</p>
          </div>
          <div className="flex gap-2">
            <Button variant="outline" size="sm" className="gap-2" onClick={() => handleComingSoon("PDF Export")}>
              <FileText className="h-4 w-4" /> Export PDF
            </Button>
            <Button variant="outline" size="sm" className="gap-2" onClick={() => handleComingSoon("Scheduling")}>
              <Calendar className="h-4 w-4" /> Schedule
            </Button>
          </div>
        </div>

        {isLoading ? (
          <div className="grid gap-6 lg:grid-cols-2">
            <Skeleton className="h-64 rounded-xl" />
            <Skeleton className="h-64 rounded-xl" />
          </div>
        ) : (
          <div className="grid gap-6 lg:grid-cols-2">
            <motion.div initial={{ opacity: 0, y: 20 }} animate={{ opacity: 1, y: 0 }} className="glass-card rounded-xl p-6">
              <div className="flex items-center gap-2 mb-4">
                <FileText className="h-4 w-4 text-primary" />
                <h3 className="text-sm font-semibold text-foreground">Executive Summary</h3>
              </div>
              <div className="space-y-3 text-sm text-muted-foreground leading-relaxed">
                <p>
                  Current monthly telemetry spend stands at <span className="font-semibold text-foreground">${totalSpend.toLocaleString()}</span>,
                  with an identified optimization potential of <span className="font-semibold text-success">${optimizable.toLocaleString()}</span> ({pctReduction}% reduction).
                </p>
                <p>
                  Key findings include <span className="font-semibold text-destructive">{inactiveRules} inactive detection rules</span> consuming
                  resources without generating actionable alerts, and <span className="font-semibold text-warning">{lowValueCount} low-value log sources</span> with
                  minimal detection contribution.
                </p>
                <p>
                  Recommended immediate actions: disable zero-value log sources, tune high-noise detection rules,
                  and implement tiered retention policies for archival data.
                </p>
              </div>
            </motion.div>

            <motion.div initial={{ opacity: 0, y: 20 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: 0.1 }} className="glass-card rounded-xl p-6">
              <h3 className="text-sm font-semibold text-foreground mb-4">Cost Reduction Breakdown</h3>
              <ResponsiveContainer width="100%" height={220}>
                <PieChart>
                  <Pie data={costBreakdown} cx="50%" cy="50%" innerRadius={60} outerRadius={90} paddingAngle={4} dataKey="value">
                    {costBreakdown.map((entry, i) => (
                      <Cell key={i} fill={entry.color} />
                    ))}
                  </Pie>
                  <Tooltip
                    contentStyle={{
                      backgroundColor: "hsl(217, 45%, 12%)",
                      border: "1px solid hsl(217, 30%, 20%)",
                      borderRadius: "8px",
                      color: "hsl(210, 40%, 96%)",
                      fontSize: "12px",
                    }}
                    formatter={(value: number) => [`$${value.toLocaleString()}`, ""]}
                  />
                </PieChart>
              </ResponsiveContainer>
              <div className="flex justify-center gap-4 text-xs">
                {costBreakdown.map((item, i) => (
                  <div key={i} className="flex items-center gap-1.5">
                    <div className="h-2.5 w-2.5 rounded-full" style={{ backgroundColor: item.color }} />
                    <span className="text-muted-foreground">{item.name}</span>
                  </div>
                ))}
              </div>
            </motion.div>
          </div>
        )}
      </div>
    </DashboardLayout>
  );
};

export default ExecutiveReports;

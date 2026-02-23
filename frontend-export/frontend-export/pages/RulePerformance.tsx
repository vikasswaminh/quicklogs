import { DashboardLayout } from "@/components/layout/DashboardLayout";
import { useAuth } from "@/hooks/use-auth";
import { useDetectionRules } from "@/hooks/use-data";
import { motion } from "framer-motion";
import { Badge } from "@/components/ui/badge";
import { Skeleton } from "@/components/ui/skeleton";
import { ShieldOff, AlertTriangle, ShieldCheck } from "lucide-react";

const RulePerformance = () => {
  const { user } = useAuth();
  const { data: rules, isLoading } = useDetectionRules(user?.id);

  const deadRules = rules?.filter((r) => r.alerts_triggered === 0).length ?? 0;
  const noiseRules = rules?.filter((r) => r.false_positives > r.true_positives * 10).length ?? 0;
  const highImpact = rules?.filter((r) => r.true_positives > r.false_positives).length ?? 0;

  const widgets = [
    { label: "Dead Rules", value: deadRules, icon: ShieldOff, colorClass: "text-destructive", bgClass: "bg-destructive/10" },
    { label: "High Noise Rules", value: noiseRules, icon: AlertTriangle, colorClass: "text-warning", bgClass: "bg-warning/10" },
    { label: "High Impact Rules", value: highImpact, icon: ShieldCheck, colorClass: "text-success", bgClass: "bg-success/10" },
  ];

  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div>
          <h1 className="text-2xl font-bold text-foreground">Rule Performance</h1>
          <p className="text-sm text-muted-foreground">
            Identify dead, noisy, and high-impact detection rules
          </p>
        </div>

        {isLoading ? (
          <div className="grid gap-4 sm:grid-cols-3">
            {[...Array(3)].map((_, i) => <Skeleton key={i} className="h-24 rounded-xl" />)}
          </div>
        ) : (
          <div className="grid gap-4 sm:grid-cols-3">
            {widgets.map((w, i) => (
              <motion.div
                key={i}
                initial={{ opacity: 0, y: 20 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ delay: i * 0.1 }}
                className="glass-card rounded-xl p-5 flex items-center gap-4"
              >
                <div className={`rounded-lg p-3 ${w.bgClass}`}>
                  <w.icon className={`h-5 w-5 ${w.colorClass}`} />
                </div>
                <div>
                  <p className="text-2xl font-bold text-foreground">{w.value}</p>
                  <p className="text-sm text-muted-foreground">{w.label}</p>
                </div>
              </motion.div>
            ))}
          </div>
        )}

        {isLoading ? (
          <Skeleton className="h-96 rounded-xl" />
        ) : (
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ delay: 0.3 }}
            className="glass-card rounded-xl p-5"
          >
            <div className="overflow-x-auto">
              <table className="w-full text-sm">
                <thead>
                  <tr className="border-b border-border text-left">
                    <th className="pb-3 font-medium text-muted-foreground">Rule Name</th>
                    <th className="pb-3 font-medium text-muted-foreground">Alerts</th>
                    <th className="pb-3 font-medium text-muted-foreground">True Positives</th>
                    <th className="pb-3 font-medium text-muted-foreground">False Positives</th>
                    <th className="pb-3 font-medium text-muted-foreground">Cost Impact</th>
                    <th className="pb-3 font-medium text-muted-foreground">AI Action</th>
                  </tr>
                </thead>
                <tbody>
                  {(rules ?? []).map((rule) => (
                    <tr key={rule.id} className="border-b border-border/50 transition-colors hover:bg-secondary/30">
                      <td className="py-3 font-medium text-foreground">{rule.name}</td>
                      <td className="py-3 text-foreground">{rule.alerts_triggered.toLocaleString()}</td>
                      <td className="py-3 text-success">{rule.true_positives.toLocaleString()}</td>
                      <td className="py-3 text-destructive">{rule.false_positives.toLocaleString()}</td>
                      <td className="py-3 text-foreground">${Number(rule.cost_impact).toLocaleString()}</td>
                      <td className="py-3">
                        <Badge
                          variant={
                            rule.ai_optimization_action?.includes("Keep") ? "secondary" :
                            rule.ai_optimization_action?.includes("Remove") || rule.ai_optimization_action?.includes("Disable") ? "destructive" : "outline"
                          }
                          className="text-xs"
                        >
                          {rule.ai_optimization_action}
                        </Badge>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </motion.div>
        )}
      </div>
    </DashboardLayout>
  );
};

export default RulePerformance;

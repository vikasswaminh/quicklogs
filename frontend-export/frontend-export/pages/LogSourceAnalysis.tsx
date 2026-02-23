import { DashboardLayout } from "@/components/layout/DashboardLayout";
import { useAuth } from "@/hooks/use-auth";
import { useTelemetrySources } from "@/hooks/use-data";
import { motion } from "framer-motion";
import { Badge } from "@/components/ui/badge";
import { Skeleton } from "@/components/ui/skeleton";
import { Search } from "lucide-react";
import { useState } from "react";

const LogSourceAnalysis = () => {
  const { user } = useAuth();
  const { data: sources, isLoading } = useTelemetrySources(user?.id);
  const [search, setSearch] = useState("");

  const filtered = (sources ?? []).filter((s) =>
    s.name.toLowerCase().includes(search.toLowerCase())
  );

  const getScoreColor = (score: number) => {
    if (score >= 70) return "text-success";
    if (score >= 40) return "text-warning";
    return "text-destructive";
  };

  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div>
          <h1 className="text-2xl font-bold text-foreground">Log Source Analysis</h1>
          <p className="text-sm text-muted-foreground">
            Analyze ingestion volume, cost, and detection value for each log source
          </p>
        </div>

        {isLoading ? (
          <Skeleton className="h-96 rounded-xl" />
        ) : (
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            className="glass-card rounded-xl p-5"
          >
            <div className="mb-4 flex items-center gap-3">
              <div className="flex items-center gap-2 rounded-lg border border-border bg-secondary/50 px-3 py-1.5">
                <Search className="h-4 w-4 text-muted-foreground" />
                <input
                  type="text"
                  placeholder="Filter log sources..."
                  value={search}
                  onChange={(e) => setSearch(e.target.value)}
                  className="w-64 bg-transparent text-sm text-foreground placeholder:text-muted-foreground outline-none"
                />
              </div>
              <span className="text-xs text-muted-foreground">{filtered.length} sources</span>
            </div>

            <div className="overflow-x-auto">
              <table className="w-full text-sm">
                <thead>
                  <tr className="border-b border-border text-left">
                    <th className="pb-3 font-medium text-muted-foreground">Log Source</th>
                    <th className="pb-3 font-medium text-muted-foreground">Volume (GB)</th>
                    <th className="pb-3 font-medium text-muted-foreground">Monthly Cost</th>
                    <th className="pb-3 font-medium text-muted-foreground">Alerts</th>
                    <th className="pb-3 font-medium text-muted-foreground">TP Rate</th>
                    <th className="pb-3 font-medium text-muted-foreground">AI Score</th>
                    <th className="pb-3 font-medium text-muted-foreground">Suggestion</th>
                  </tr>
                </thead>
                <tbody>
                  {filtered.map((row) => (
                    <tr key={row.id} className="border-b border-border/50 transition-colors hover:bg-secondary/30">
                      <td className="py-3 font-medium text-foreground">{row.name}</td>
                      <td className="py-3 text-foreground">{Number(row.volume_gb)}</td>
                      <td className="py-3 text-foreground">${Number(row.monthly_cost).toLocaleString()}</td>
                      <td className="py-3 text-foreground">{row.alerts_generated.toLocaleString()}</td>
                      <td className="py-3 text-foreground">{Number(row.true_positive_rate)}%</td>
                      <td className={`py-3 font-semibold ${getScoreColor(row.ai_value_score)}`}>
                        {row.ai_value_score}
                      </td>
                      <td className="py-3">
                        <Badge
                          variant={
                            row.optimization_suggestion?.includes("Keep") ? "secondary" :
                            row.optimization_suggestion?.includes("Disable") ? "destructive" : "outline"
                          }
                          className="text-xs"
                        >
                          {row.optimization_suggestion}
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

export default LogSourceAnalysis;

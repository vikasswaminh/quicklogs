import { motion } from "framer-motion";
import { Badge } from "@/components/ui/badge";
import { Skeleton } from "@/components/ui/skeleton";

interface LowValueTableProps {
  data: Array<{ name: string; cost: number; detectionPct: number; recommendation: string }>;
  isLoading: boolean;
}

export function LowValueTable({ data, isLoading }: LowValueTableProps) {
  if (isLoading) {
    return <Skeleton className="h-64 rounded-xl" />;
  }

  if (data.length === 0) {
    return (
      <div className="glass-card rounded-xl p-8 text-center">
        <p className="text-muted-foreground">No low-value log sources detected. Great efficiency!</p>
      </div>
    );
  }

  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.4, delay: 0.4 }}
      className="glass-card rounded-xl p-5"
    >
      <h3 className="mb-4 text-sm font-semibold text-foreground">
        Low Value Log Sources
      </h3>
      <div className="overflow-x-auto">
        <table className="w-full text-sm">
          <thead>
            <tr className="border-b border-border text-left">
              <th className="pb-3 font-medium text-muted-foreground">Source Name</th>
              <th className="pb-3 font-medium text-muted-foreground">Monthly Cost</th>
              <th className="pb-3 font-medium text-muted-foreground">Detection Contribution</th>
              <th className="pb-3 font-medium text-muted-foreground">Recommendation</th>
            </tr>
          </thead>
          <tbody>
            {data.map((source, i) => (
              <tr key={i} className="border-b border-border/50 transition-colors hover:bg-secondary/30">
                <td className="py-3 font-medium text-foreground">{source.name}</td>
                <td className="py-3 text-foreground">${source.cost.toLocaleString()}</td>
                <td className="py-3">
                  <span className="text-destructive font-medium">{source.detectionPct}%</span>
                </td>
                <td className="py-3">
                  <Badge
                    variant={source.recommendation.includes("Disable") ? "destructive" : "secondary"}
                    className="text-xs"
                  >
                    {source.recommendation}
                  </Badge>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </motion.div>
  );
}

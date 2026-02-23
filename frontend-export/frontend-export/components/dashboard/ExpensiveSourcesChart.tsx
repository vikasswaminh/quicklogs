import { motion } from "framer-motion";
import {
  BarChart,
  Bar,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  ResponsiveContainer,
} from "recharts";
import { Skeleton } from "@/components/ui/skeleton";

interface ExpensiveSourcesChartProps {
  data: Array<{ source: string; cost: number }>;
  isLoading: boolean;
}

export function ExpensiveSourcesChart({ data, isLoading }: ExpensiveSourcesChartProps) {
  if (isLoading) {
    return <Skeleton className="h-[340px] rounded-xl" />;
  }

  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.4, delay: 0.3 }}
      className="glass-card rounded-xl p-5"
    >
      <h3 className="mb-4 text-sm font-semibold text-foreground">
        Top Expensive Log Sources
      </h3>
      <ResponsiveContainer width="100%" height={280}>
        <BarChart data={data} layout="vertical" margin={{ left: 20 }}>
          <CartesianGrid strokeDasharray="3 3" stroke="hsl(217, 30%, 20%)" horizontal={false} />
          <XAxis type="number" stroke="hsl(215, 20%, 55%)" fontSize={12} tickLine={false} tickFormatter={(v) => `$${(v / 1000).toFixed(0)}k`} />
          <YAxis dataKey="source" type="category" stroke="hsl(215, 20%, 55%)" fontSize={11} tickLine={false} width={130} />
          <Tooltip
            contentStyle={{
              backgroundColor: "hsl(217, 45%, 12%)",
              border: "1px solid hsl(217, 30%, 20%)",
              borderRadius: "8px",
              color: "hsl(210, 40%, 96%)",
              fontSize: "12px",
            }}
            formatter={(value: number) => [`$${value.toLocaleString()}`, "Monthly Cost"]}
          />
          <Bar dataKey="cost" fill="hsl(243, 75%, 59%)" radius={[0, 6, 6, 0]} barSize={20} />
        </BarChart>
      </ResponsiveContainer>
    </motion.div>
  );
}

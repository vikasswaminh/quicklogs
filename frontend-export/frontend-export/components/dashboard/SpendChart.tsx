import { motion } from "framer-motion";
import {
  LineChart,
  Line,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  ResponsiveContainer,
  Legend,
} from "recharts";
import { Skeleton } from "@/components/ui/skeleton";

interface SpendChartProps {
  data: Array<{ month: string; spend: number; optimized: number }>;
  isLoading: boolean;
}

export function SpendChart({ data, isLoading }: SpendChartProps) {
  if (isLoading) {
    return <Skeleton className="h-[340px] rounded-xl" />;
  }

  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.4, delay: 0.2 }}
      className="glass-card rounded-xl p-5"
    >
      <h3 className="mb-4 text-sm font-semibold text-foreground">
        Telemetry Spend Over Time
      </h3>
      <ResponsiveContainer width="100%" height={280}>
        <LineChart data={data}>
          <CartesianGrid strokeDasharray="3 3" stroke="hsl(217, 30%, 20%)" />
          <XAxis dataKey="month" stroke="hsl(215, 20%, 55%)" fontSize={12} tickLine={false} />
          <YAxis stroke="hsl(215, 20%, 55%)" fontSize={12} tickLine={false} tickFormatter={(v) => `$${(v / 1000).toFixed(0)}k`} />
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
          <Legend wrapperStyle={{ fontSize: "12px", color: "hsl(215, 20%, 55%)" }} />
          <Line type="monotone" dataKey="spend" name="Current Spend" stroke="hsl(243, 75%, 59%)" strokeWidth={2.5} dot={{ fill: "hsl(243, 75%, 59%)", r: 4 }} activeDot={{ r: 6 }} />
          <Line type="monotone" dataKey="optimized" name="Optimized" stroke="hsl(188, 85%, 53%)" strokeWidth={2.5} strokeDasharray="5 5" dot={{ fill: "hsl(188, 85%, 53%)", r: 4 }} />
        </LineChart>
      </ResponsiveContainer>
    </motion.div>
  );
}

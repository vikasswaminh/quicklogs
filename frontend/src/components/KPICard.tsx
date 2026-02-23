import { useEffect, useState } from "react";
import { TrendingUp, TrendingDown, Minus, LucideIcon } from "lucide-react";
import { cn } from "@/lib/utils";

interface KPICardProps {
  title: string;
  value: number;
  prefix?: string;
  suffix?: string;
  change?: number;
  changeLabel?: string;
  icon: LucideIcon;
  accentColor?: "primary" | "accent" | "success" | "warning" | "destructive";
  isLoading?: boolean;
}

export function KPICard({
  title,
  value,
  prefix = "",
  suffix = "",
  change,
  changeLabel,
  icon: Icon,
  accentColor = "primary",
  isLoading = false,
}: KPICardProps) {
  const [displayValue, setDisplayValue] = useState(0);

  // Animate counter on mount/value change
  useEffect(() => {
    if (isLoading) return;
    
    const duration = 1200;
    const steps = 40;
    const increment = value / steps;
    let current = 0;
    
    const timer = setInterval(() => {
      current += increment;
      if (current >= value) {
        setDisplayValue(value);
        clearInterval(timer);
      } else {
        setDisplayValue(Math.floor(current));
      }
    }, duration / steps);
    
    return () => clearInterval(timer);
  }, [value, isLoading]);

  // Color mappings for gradient backgrounds
  const colorMap = {
    primary: "from-primary/20 to-primary/5 border-primary/20",
    accent: "from-accent/20 to-accent/5 border-accent/20",
    success: "from-success/20 to-success/5 border-success/20",
    warning: "from-warning/20 to-warning/5 border-warning/20",
    destructive: "from-destructive/20 to-destructive/5 border-destructive/20",
  };

  const iconColorMap = {
    primary: "text-primary",
    accent: "text-accent",
    success: "text-success",
    warning: "text-warning",
    destructive: "text-destructive",
  };

  const TrendIcon = change && change > 0 ? TrendingUp : change && change < 0 ? TrendingDown : Minus;

  if (isLoading) {
    return (
      <div className="glass-card rounded-xl p-5 animate-pulse">
        <div className="h-24 bg-muted/50 rounded-lg" />
      </div>
    );
  }

  return (
    <div
      className={cn(
        "glass-card rounded-xl p-5 bg-gradient-to-br animate-fade-in",
        colorMap[accentColor]
      )}
    >
      <div className="flex items-start justify-between">
        <div className="space-y-3">
          <p className="text-sm font-medium text-muted-foreground">{title}</p>
          <p className="text-3xl font-bold tracking-tight text-foreground">
            {prefix}
            {displayValue.toLocaleString()}
            {suffix}
          </p>
          {change !== undefined && (
            <div className="flex items-center gap-1.5">
              <TrendIcon
                className={cn(
                  "h-3.5 w-3.5",
                  change > 0 ? "text-success" : change < 0 ? "text-destructive" : "text-muted-foreground"
                )}
              />
              <span
                className={cn(
                  "text-xs font-medium",
                  change > 0 ? "text-success" : change < 0 ? "text-destructive" : "text-muted-foreground"
                )}
              >
                {Math.abs(change)}% {changeLabel}
              </span>
            </div>
          )}
        </div>
        <div className={cn("rounded-lg bg-background/50 p-2.5", iconColorMap[accentColor])}>
          <Icon className="h-5 w-5" />
        </div>
      </div>
    </div>
  );
}

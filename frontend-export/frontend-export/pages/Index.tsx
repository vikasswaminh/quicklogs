import { useState, useEffect } from "react";
import { DashboardLayout } from "@/components/layout/DashboardLayout";
import { KPICard } from "@/components/dashboard/KPICard";
import { SpendChart } from "@/components/dashboard/SpendChart";
import { ExpensiveSourcesChart } from "@/components/dashboard/ExpensiveSourcesChart";
import { LowValueTable } from "@/components/dashboard/LowValueTable";
import { OnboardingWizard } from "@/components/onboarding/OnboardingWizard";
import { useAuth } from "@/hooks/use-auth";
import { useTelemetrySources, useSpendHistory, useDetectionRules } from "@/hooks/use-data";
import { DollarSign, PiggyBank, Gauge, ShieldOff } from "lucide-react";
import { Skeleton } from "@/components/ui/skeleton";

const Index = () => {
  const { user } = useAuth();
  const [showOnboarding, setShowOnboarding] = useState(false);

  useEffect(() => {
    if (user) {
      const key = `tg_onboarded_${user.id}`;
      if (!localStorage.getItem(key)) {
        setShowOnboarding(true);
      }
    }
  }, [user]);

  const completeOnboarding = () => {
    if (user) localStorage.setItem(`tg_onboarded_${user.id}`, "1");
    setShowOnboarding(false);
  };
  const { data: sources, isLoading: sourcesLoading } = useTelemetrySources(user?.id);
  const { data: spendHistory, isLoading: spendLoading } = useSpendHistory(user?.id);
  const { data: rules, isLoading: rulesLoading } = useDetectionRules(user?.id);

  const isLoading = sourcesLoading || spendLoading || rulesLoading;

  const monthlySpend = sources?.reduce((sum, s) => sum + Number(s.monthly_cost), 0) ?? 0;
  const lowValueSources = sources?.filter((s) => Number(s.ai_value_score) < 30) ?? [];
  const projectedSavings = lowValueSources.reduce((sum, s) => sum + Number(s.monthly_cost), 0);
  const totalScore = sources?.length
    ? Math.round(sources.reduce((sum, s) => sum + Number(s.ai_value_score), 0) / sources.length)
    : 0;
  const inactiveRules = rules?.filter((r) => r.status === "inactive").length ?? 0;

  const expensiveSources = (sources ?? [])
    .sort((a, b) => Number(b.monthly_cost) - Number(a.monthly_cost))
    .slice(0, 7)
    .map((s) => ({ source: s.name, cost: Number(s.monthly_cost) }));

  const lowValueTableData = lowValueSources.map((s) => ({
    name: s.name,
    cost: Number(s.monthly_cost),
    detectionPct: Number(s.detection_contribution_pct),
    recommendation: s.optimization_suggestion ?? "Review",
  }));

  const spendChartData = (spendHistory ?? []).map((h) => ({
    month: h.month.replace("2025-", "").replace("2026-", ""),
    spend: Number(h.spend),
    optimized: Number(h.optimized_spend),
  }));

  const monthNames: Record<string, string> = { "09": "Sep", "10": "Oct", "11": "Nov", "12": "Dec", "01": "Jan", "02": "Feb" };
  const chartData = spendChartData.map((d) => ({ ...d, month: monthNames[d.month] || d.month }));

  return (
    <DashboardLayout>
      {showOnboarding && (
        <OnboardingWizard onComplete={completeOnboarding} onSkip={completeOnboarding} />
      )}
      <div className="space-y-6">
        <div>
          <h1 className="text-2xl font-bold text-foreground">Dashboard</h1>
          <p className="text-sm text-muted-foreground">
            Monitor your telemetry spend and optimization opportunities
          </p>
        </div>

        {isLoading ? (
          <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
            {[...Array(4)].map((_, i) => (
              <Skeleton key={i} className="h-32 rounded-xl" />
            ))}
          </div>
        ) : (
          <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
            <KPICard
              title="Monthly Telemetry Spend"
              value={monthlySpend}
              prefix="$"
              icon={<DollarSign className="h-5 w-5" />}
              accentColor="primary"
            />
            <KPICard
              title="Projected Savings"
              value={projectedSavings}
              prefix="$"
              icon={<PiggyBank className="h-5 w-5" />}
              accentColor="success"
            />
            <KPICard
              title="Telemetry Efficiency"
              value={totalScore}
              suffix="%"
              icon={<Gauge className="h-5 w-5" />}
              accentColor="warning"
            />
            <KPICard
              title="Inactive Rules"
              value={inactiveRules}
              icon={<ShieldOff className="h-5 w-5" />}
              accentColor="destructive"
            />
          </div>
        )}

        <div className="grid gap-6 lg:grid-cols-2">
          <SpendChart data={chartData} isLoading={spendLoading} />
          <ExpensiveSourcesChart data={expensiveSources} isLoading={sourcesLoading} />
        </div>

        <LowValueTable data={lowValueTableData} isLoading={sourcesLoading} />
      </div>
    </DashboardLayout>
  );
};

export default Index;

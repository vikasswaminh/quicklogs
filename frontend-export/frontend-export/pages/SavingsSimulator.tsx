import { DashboardLayout } from "@/components/layout/DashboardLayout";
import { useAuth } from "@/hooks/use-auth";
import { useTelemetrySources } from "@/hooks/use-data";
import { motion } from "framer-motion";
import { useState } from "react";
import { Slider } from "@/components/ui/slider";
import { Switch } from "@/components/ui/switch";
import { Button } from "@/components/ui/button";
import { DollarSign, ShieldAlert, FileCheck, Save } from "lucide-react";
import { supabase } from "@/integrations/supabase/client";
import { useToast } from "@/hooks/use-toast";
import { Skeleton } from "@/components/ui/skeleton";

const SavingsSimulator = () => {
  const { user } = useAuth();
  const { data: sources, isLoading } = useTelemetrySources(user?.id);
  const { toast } = useToast();
  const [retentionDays, setRetentionDays] = useState([30]);
  const [disableDebug, setDisableDebug] = useState(false);
  const [disableHealth, setDisableHealth] = useState(false);
  const [archiveTier, setArchiveTier] = useState(false);
  const [saving, setSaving] = useState(false);

  const debugCost = sources?.find((s) => s.name === "Debug Syslogs")?.monthly_cost ?? 2400;
  const healthCost = sources?.find((s) => s.name === "Health Check Logs")?.monthly_cost ?? 1800;

  const lowValueTotal = (sources ?? [])
    .filter((s) => s.ai_value_score < 30)
    .reduce((sum, s) => sum + Number(s.monthly_cost), 0);

  const retentionSavings = Math.round((30 - retentionDays[0]) * 180);
  const debugSavings = disableDebug ? Number(debugCost) : 0;
  const healthSavings = disableHealth ? Number(healthCost) : 0;
  const archiveSavings = archiveTier ? 3200 : 0;
  const totalSavings = Math.max(0, retentionSavings + debugSavings + healthSavings + archiveSavings);

  const riskScore = Math.min(100, Math.max(5, 15 + (retentionDays[0] < 14 ? 20 : 0) + (retentionDays[0] < 7 ? 25 : 0)));
  const complianceImpact = retentionDays[0] >= 14 ? "Low" : retentionDays[0] >= 7 ? "Medium" : "High";

  const handleSave = async () => {
    if (!user) return;
    setSaving(true);
    const { error } = await supabase.from("saved_simulations").insert({
      user_id: user.id,
      name: `Simulation ${new Date().toLocaleDateString()}`,
      config: { retentionDays: retentionDays[0], disableDebug, disableHealth, archiveTier },
      estimated_savings: totalSavings,
      detection_risk_score: riskScore,
      compliance_impact: complianceImpact,
    });
    setSaving(false);
    if (error) {
      toast({ title: "Error", description: error.message, variant: "destructive" });
    } else {
      toast({ title: "Saved!", description: "Simulation scenario saved successfully." });
    }
  };

  const projections = [
    { label: "Estimated Monthly Savings", value: `$${totalSavings.toLocaleString()}`, icon: DollarSign, color: "text-success" },
    { label: "Detection Risk Score", value: `${riskScore}/100`, icon: ShieldAlert, color: riskScore > 30 ? "text-destructive" : "text-warning" },
    { label: "Compliance Impact", value: complianceImpact, icon: FileCheck, color: complianceImpact === "Low" ? "text-success" : complianceImpact === "Medium" ? "text-warning" : "text-destructive" },
  ];

  if (isLoading) {
    return (
      <DashboardLayout>
        <div className="space-y-6">
          <Skeleton className="h-8 w-64" />
          <div className="grid gap-6 lg:grid-cols-2">
            <Skeleton className="h-80 rounded-xl" />
            <Skeleton className="h-80 rounded-xl" />
          </div>
        </div>
      </DashboardLayout>
    );
  }

  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-2xl font-bold text-foreground">Savings Simulator</h1>
            <p className="text-sm text-muted-foreground">
              Model optimization scenarios and see projected impact in real-time
            </p>
          </div>
          <Button onClick={handleSave} disabled={saving} size="sm" className="gap-2">
            <Save className="h-4 w-4" /> Save Scenario
          </Button>
        </div>

        <div className="grid gap-6 lg:grid-cols-2">
          <motion.div initial={{ opacity: 0, y: 20 }} animate={{ opacity: 1, y: 0 }} className="glass-card rounded-xl p-6 space-y-6">
            <h3 className="text-sm font-semibold text-foreground">Simulation Controls</h3>

            <div className="space-y-2">
              <div className="flex justify-between text-sm">
                <span className="text-muted-foreground">Retention Days</span>
                <span className="font-medium text-foreground">{retentionDays[0]} days</span>
              </div>
              <Slider value={retentionDays} onValueChange={setRetentionDays} min={3} max={90} step={1} />
            </div>

            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-foreground">Disable Debug Syslogs</p>
                <p className="text-xs text-muted-foreground">Saves ~${Number(debugCost).toLocaleString()}/mo</p>
              </div>
              <Switch checked={disableDebug} onCheckedChange={setDisableDebug} />
            </div>

            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-foreground">Disable Health Check Logs</p>
                <p className="text-xs text-muted-foreground">Saves ~${Number(healthCost).toLocaleString()}/mo</p>
              </div>
              <Switch checked={disableHealth} onCheckedChange={setDisableHealth} />
            </div>

            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-foreground">Enable Archive Tier</p>
                <p className="text-xs text-muted-foreground">Move cold data to low-cost storage</p>
              </div>
              <Switch checked={archiveTier} onCheckedChange={setArchiveTier} />
            </div>
          </motion.div>

          <div className="space-y-4">
            {projections.map((p, i) => (
              <motion.div key={i} initial={{ opacity: 0, x: 20 }} animate={{ opacity: 1, x: 0 }} transition={{ delay: i * 0.1 }} className="glass-card rounded-xl p-5 flex items-center gap-4">
                <div className="rounded-lg bg-secondary p-3">
                  <p.icon className={`h-5 w-5 ${p.color}`} />
                </div>
                <div>
                  <p className="text-sm text-muted-foreground">{p.label}</p>
                  <p className={`text-2xl font-bold ${p.color}`}>{p.value}</p>
                </div>
              </motion.div>
            ))}
          </div>
        </div>
      </div>
    </DashboardLayout>
  );
};

export default SavingsSimulator;

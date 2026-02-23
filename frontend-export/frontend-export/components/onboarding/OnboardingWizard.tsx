import { useState } from "react";
import { motion, AnimatePresence } from "framer-motion";
import { ArrowRight, Check, Database, Plug, Shield, Sparkles, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useToast } from "@/hooks/use-toast";
import { Progress } from "@/components/ui/progress";

interface OnboardingWizardProps {
  onComplete: () => void;
  onSkip: () => void;
}

const STEPS = [
  { title: "Welcome", icon: Sparkles, desc: "Let's set up your telemetry optimization" },
  { title: "Connect SIEM", icon: Plug, desc: "Link your security platform" },
  { title: "Configure Sources", icon: Database, desc: "Select log sources to analyze" },
  { title: "Ready!", icon: Shield, desc: "You're all set to start saving" },
];

const SIEM_OPTIONS = [
  { name: "Splunk", color: "hsl(142, 71%, 45%)" },
  { name: "Microsoft Sentinel", color: "hsl(207, 90%, 54%)" },
  { name: "Elastic", color: "hsl(38, 92%, 50%)" },
  { name: "Datadog", color: "hsl(270, 60%, 55%)" },
  { name: "Other", color: "hsl(215, 20%, 55%)" },
];

const SOURCE_OPTIONS = [
  "Windows Event Logs", "Firewall Logs", "DNS Query Logs", "Cloud Trail",
  "Endpoint Telemetry", "Email Gateway", "Auth Logs", "VPN Logs",
];

export function OnboardingWizard({ onComplete, onSkip }: OnboardingWizardProps) {
  const [step, setStep] = useState(0);
  const [selectedSiem, setSelectedSiem] = useState<string | null>(null);
  const [apiKey, setApiKey] = useState("");
  const [selectedSources, setSelectedSources] = useState<string[]>([]);
  const { toast } = useToast();

  const progress = ((step + 1) / STEPS.length) * 100;

  const toggleSource = (s: string) => {
    setSelectedSources((prev) => prev.includes(s) ? prev.filter((x) => x !== s) : [...prev, s]);
  };

  const handleNext = () => {
    if (step === 1 && !selectedSiem) {
      toast({ title: "Select a SIEM", description: "Choose your platform to continue.", variant: "destructive" });
      return;
    }
    if (step < STEPS.length - 1) {
      setStep(step + 1);
    } else {
      onComplete();
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-background/90 backdrop-blur-sm">
      <motion.div
        initial={{ opacity: 0, scale: 0.95 }}
        animate={{ opacity: 1, scale: 1 }}
        className="relative mx-4 w-full max-w-lg rounded-2xl border border-border bg-card p-8 shadow-2xl"
      >
        <button onClick={onSkip} className="absolute right-4 top-4 text-muted-foreground hover:text-foreground transition-colors">
          <X className="h-5 w-5" />
        </button>

        <Progress value={progress} className="mb-6 h-1.5" />

        <div className="mb-2 flex items-center gap-2 text-xs text-muted-foreground">
          Step {step + 1} of {STEPS.length}
        </div>

        <AnimatePresence mode="wait">
          <motion.div
            key={step}
            initial={{ opacity: 0, x: 20 }}
            animate={{ opacity: 1, x: 0 }}
            exit={{ opacity: 0, x: -20 }}
            transition={{ duration: 0.25 }}
          >
            {/* Step 0: Welcome */}
            {step === 0 && (
              <div className="space-y-4">
                <div className="flex h-14 w-14 items-center justify-center rounded-xl bg-primary/10">
                  <Sparkles className="h-7 w-7 text-primary" />
                </div>
                <h2 className="text-2xl font-bold text-foreground">Welcome to TelemetryGuard</h2>
                <p className="text-muted-foreground leading-relaxed">
                  We'll guide you through connecting your SIEM, selecting log sources, and activating
                  AI-powered cost optimization. This takes about 2 minutes.
                </p>
              </div>
            )}

            {/* Step 1: SIEM Selection */}
            {step === 1 && (
              <div className="space-y-4">
                <h2 className="text-xl font-bold text-foreground">Connect your SIEM</h2>
                <p className="text-sm text-muted-foreground">Select your primary security platform</p>
                <div className="grid grid-cols-2 gap-3">
                  {SIEM_OPTIONS.map((siem) => (
                    <button
                      key={siem.name}
                      onClick={() => setSelectedSiem(siem.name)}
                      className={`rounded-xl border p-4 text-left transition-all ${
                        selectedSiem === siem.name
                          ? "border-primary bg-primary/10"
                          : "border-border bg-secondary/30 hover:border-border hover:bg-secondary/50"
                      }`}
                    >
                      <div className="flex h-8 w-8 items-center justify-center rounded-lg text-xs font-bold" style={{ backgroundColor: `${siem.color}20`, color: siem.color }}>
                        {siem.name[0]}
                      </div>
                      <p className="mt-2 text-sm font-medium">{siem.name}</p>
                    </button>
                  ))}
                </div>
                {selectedSiem && (
                  <div className="space-y-2 pt-2">
                    <Label>API Token (optional for demo)</Label>
                    <Input placeholder="paste your HEC token or API key" value={apiKey} onChange={(e) => setApiKey(e.target.value)} />
                    <p className="text-xs text-muted-foreground">Leave blank to use demo data</p>
                  </div>
                )}
              </div>
            )}

            {/* Step 2: Source Selection */}
            {step === 2 && (
              <div className="space-y-4">
                <h2 className="text-xl font-bold text-foreground">Select log sources</h2>
                <p className="text-sm text-muted-foreground">Choose which sources to analyze — you can change this later</p>
                <div className="grid grid-cols-2 gap-2">
                  {SOURCE_OPTIONS.map((s) => (
                    <button
                      key={s}
                      onClick={() => toggleSource(s)}
                      className={`flex items-center gap-2 rounded-lg border px-3 py-2.5 text-sm transition-all ${
                        selectedSources.includes(s)
                          ? "border-primary bg-primary/10 text-foreground"
                          : "border-border text-muted-foreground hover:bg-secondary/40"
                      }`}
                    >
                      {selectedSources.includes(s) && <Check className="h-3.5 w-3.5 text-primary" />}
                      {s}
                    </button>
                  ))}
                </div>
              </div>
            )}

            {/* Step 3: Complete */}
            {step === 3 && (
              <div className="space-y-4 text-center">
                <div className="mx-auto flex h-16 w-16 items-center justify-center rounded-full bg-success/10">
                  <Check className="h-8 w-8 text-success" />
                </div>
                <h2 className="text-2xl font-bold text-foreground">You're all set!</h2>
                <p className="text-muted-foreground">
                  {selectedSiem ? `Connected to ${selectedSiem}` : "Demo mode active"} with{" "}
                  {selectedSources.length || "all"} sources selected. AI scoring will begin analyzing
                  your telemetry data immediately.
                </p>
                <div className="rounded-xl border border-border bg-secondary/30 p-4 text-left">
                  <p className="text-xs font-semibold text-foreground mb-2">What happens next:</p>
                  <ul className="space-y-1.5 text-xs text-muted-foreground">
                    <li className="flex items-center gap-2"><Check className="h-3 w-3 text-success" /> AI scores each log source</li>
                    <li className="flex items-center gap-2"><Check className="h-3 w-3 text-success" /> Dead detection rules identified</li>
                    <li className="flex items-center gap-2"><Check className="h-3 w-3 text-success" /> Savings projections calculated</li>
                  </ul>
                </div>
              </div>
            )}
          </motion.div>
        </AnimatePresence>

        <div className="mt-8 flex justify-between">
          {step > 0 ? (
            <Button variant="ghost" onClick={() => setStep(step - 1)}>Back</Button>
          ) : (
            <Button variant="ghost" onClick={onSkip}>Skip setup</Button>
          )}
          <Button onClick={handleNext} className="gap-2">
            {step === STEPS.length - 1 ? "Go to Dashboard" : "Continue"}
            <ArrowRight className="h-4 w-4" />
          </Button>
        </div>
      </motion.div>
    </div>
  );
}

import { useState } from "react";
import { Link } from "react-router-dom";
import { motion } from "framer-motion";
import { Check, ChevronRight, Loader2, Sparkles } from "lucide-react";
import { Button } from "@/components/ui/button";
import { PublicLayout } from "@/components/layout/PublicLayout";
import { useToast } from "@/hooks/use-toast";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

const fadeUp = {
  hidden: { opacity: 0, y: 24 },
  visible: (i: number) => ({
    opacity: 1, y: 0,
    transition: { delay: i * 0.1, duration: 0.5, ease: [0.22, 1, 0.36, 1] as [number, number, number, number] },
  }),
};

const stagger = { visible: { transition: { staggerChildren: 0.08 } } };

const PLANS = [
  {
    name: "Starter",
    price: "Free",
    period: "",
    desc: "For small teams getting started",
    features: ["Up to 10 sources", "AI value scoring", "REST API", "Community support"],
    cta: "Get Started",
    highlighted: false,
    stripePriceId: null,
  },
  {
    name: "Pro",
    price: "$299",
    period: "/mo",
    desc: "For growing security teams",
    features: ["Unlimited sources", "Savings simulator", "Executive reports", "Priority support", "Webhooks & SDKs"],
    cta: "Start Free Trial",
    highlighted: true,
    stripePriceId: "price_pro_dummy_299",
  },
  {
    name: "Enterprise",
    price: "Custom",
    period: "",
    desc: "For large organisations",
    features: ["SSO / SAML", "Dedicated tenant", "Custom integrations", "SLA & onboarding", "Volume pricing"],
    cta: "Contact Sales",
    highlighted: false,
    stripePriceId: null,
  },
];

export default function Pricing() {
  const { toast } = useToast();
  const [checkoutOpen, setCheckoutOpen] = useState(false);
  const [selectedPlan, setSelectedPlan] = useState<typeof PLANS[0] | null>(null);
  const [processing, setProcessing] = useState(false);
  const [email, setEmail] = useState("");
  const [cardNumber, setCardNumber] = useState("");

  const handleSelectPlan = (plan: typeof PLANS[0]) => {
    if (plan.name === "Starter") {
      window.location.href = "/auth";
      return;
    }
    if (plan.name === "Enterprise") {
      toast({ title: "Contact Sales", description: "Our team will reach out within 24 hours." });
      return;
    }
    setSelectedPlan(plan);
    setCheckoutOpen(true);
  };

  const handleCheckout = async () => {
    if (!email || !cardNumber) {
      toast({ title: "Missing fields", description: "Please fill all fields.", variant: "destructive" });
      return;
    }
    setProcessing(true);
    // Simulate Stripe API call
    await new Promise((r) => setTimeout(r, 2000));
    setProcessing(false);
    setCheckoutOpen(false);
    toast({
      title: "🎉 Subscription activated!",
      description: `You're now on the ${selectedPlan?.name} plan. Redirecting to dashboard…`,
    });
    setTimeout(() => { window.location.href = "/auth"; }, 1500);
  };

  return (
    <PublicLayout>
      <div className="pointer-events-none fixed inset-0 -z-10">
        <div className="absolute -left-40 -top-40 h-[600px] w-[600px] rounded-full bg-primary/[0.07] blur-[120px]" />
        <div className="absolute -right-40 top-1/3 h-[500px] w-[500px] rounded-full bg-accent/[0.06] blur-[120px]" />
      </div>

      <section className="mx-auto max-w-7xl px-6 py-16 md:py-24">
        <motion.div initial="hidden" animate="visible" variants={stagger} className="mx-auto max-w-3xl text-center">
          <motion.div variants={fadeUp} custom={0} className="mb-4 inline-flex items-center gap-2 rounded-full border border-border bg-secondary/50 px-3 py-1 text-xs font-medium text-muted-foreground">
            <Sparkles className="h-3.5 w-3.5 text-accent" /> Simple, transparent pricing
          </motion.div>
          <motion.h1 variants={fadeUp} custom={1} className="text-3xl font-bold tracking-tight sm:text-4xl md:text-5xl">
            Start optimizing in <span className="text-gradient-primary">under 5 minutes</span>
          </motion.h1>
          <motion.p variants={fadeUp} custom={2} className="mt-4 text-lg text-muted-foreground">
            Free tier includes 10 sources, full API access, and AI scoring. Scale to enterprise with volume pricing.
          </motion.p>
        </motion.div>

        <motion.div initial="hidden" animate="visible" variants={stagger} className="mx-auto mt-12 grid max-w-4xl gap-6 md:grid-cols-3">
          {PLANS.map((plan, i) => (
            <motion.div
              key={plan.name}
              variants={fadeUp}
              custom={i}
              className={`relative rounded-xl border p-6 ${
                plan.highlighted ? "border-primary/40 bg-primary/[0.06]" : "border-border bg-card/40"
              }`}
            >
              {plan.highlighted && (
                <div className="absolute -top-3 left-1/2 -translate-x-1/2 rounded-full bg-primary px-3 py-0.5 text-[11px] font-semibold text-primary-foreground">
                  Most Popular
                </div>
              )}
              <h3 className="text-lg font-semibold">{plan.name}</h3>
              <div className="mt-2 flex items-baseline gap-1">
                <span className="text-3xl font-bold">{plan.price}</span>
                {plan.period && <span className="text-sm text-muted-foreground">{plan.period}</span>}
              </div>
              <p className="mt-2 text-sm text-muted-foreground">{plan.desc}</p>
              <ul className="mt-6 space-y-2.5">
                {plan.features.map((f) => (
                  <li key={f} className="flex items-center gap-2 text-sm">
                    <Check className="h-3.5 w-3.5 text-accent" /> {f}
                  </li>
                ))}
              </ul>
              <Button
                className="mt-6 w-full"
                variant={plan.highlighted ? "default" : "outline"}
                onClick={() => handleSelectPlan(plan)}
              >
                {plan.cta}
              </Button>
            </motion.div>
          ))}
        </motion.div>
      </section>

      {/* Mock Stripe Checkout Dialog */}
      <Dialog open={checkoutOpen} onOpenChange={setCheckoutOpen}>
        <DialogContent className="sm:max-w-md">
          <DialogHeader>
            <DialogTitle>Checkout — {selectedPlan?.name} Plan</DialogTitle>
            <DialogDescription>
              {selectedPlan?.price}{selectedPlan?.period} • 14-day free trial included
            </DialogDescription>
          </DialogHeader>
          <div className="space-y-4 pt-2">
            <div className="space-y-2">
              <Label htmlFor="checkout-email">Email</Label>
              <Input id="checkout-email" placeholder="you@company.com" value={email} onChange={(e) => setEmail(e.target.value)} />
            </div>
            <div className="space-y-2">
              <Label htmlFor="card">Card Number</Label>
              <Input id="card" placeholder="4242 4242 4242 4242" value={cardNumber} onChange={(e) => setCardNumber(e.target.value)} />
            </div>
            <div className="grid grid-cols-2 gap-4">
              <div className="space-y-2">
                <Label>Expiry</Label>
                <Input placeholder="MM/YY" />
              </div>
              <div className="space-y-2">
                <Label>CVC</Label>
                <Input placeholder="123" />
              </div>
            </div>
            <Button className="w-full gap-2" onClick={handleCheckout} disabled={processing}>
              {processing ? <Loader2 className="h-4 w-4 animate-spin" /> : null}
              {processing ? "Processing…" : `Subscribe — ${selectedPlan?.price}${selectedPlan?.period}`}
            </Button>
            <p className="text-center text-xs text-muted-foreground">
              Powered by Stripe (Demo) • Cancel anytime
            </p>
          </div>
        </DialogContent>
      </Dialog>
    </PublicLayout>
  );
}

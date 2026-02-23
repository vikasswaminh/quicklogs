import { Link } from "react-router-dom";
import { motion } from "framer-motion";
import {
  ArrowRight,
  BarChart3,
  Brain,
  ChevronRight,
  Code2,
  Database,
  Layers,
  Lock,
  Shield,
  Sparkles,
  Terminal,
  Zap,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import { PublicLayout } from "@/components/layout/PublicLayout";

/* ------------------------------------------------------------------ */
/*  Shared animation helpers                                          */
/* ------------------------------------------------------------------ */
const fadeUp = {
  hidden: { opacity: 0, y: 24 },
  visible: (i: number) => ({
    opacity: 1,
    y: 0,
    transition: { delay: i * 0.1, duration: 0.5, ease: [0.22, 1, 0.36, 1] as [number, number, number, number] },
  }),
};

const stagger = {
  visible: { transition: { staggerChildren: 0.08 } },
};

/* ------------------------------------------------------------------ */
/*  Data                                                               */
/* ------------------------------------------------------------------ */
const FEATURES = [
  {
    icon: Brain,
    title: "AI Value Scoring",
    desc: "Every log source is scored against detection contribution so you instantly see what's waste and what's vital.",
  },
  {
    icon: BarChart3,
    title: "Cost Analytics",
    desc: "Real-time spend tracking with trend lines, anomaly detection, and per-source cost attribution.",
  },
  {
    icon: Shield,
    title: "Rule Performance",
    desc: "Identify dead rules, noisy rules, and high-impact rules. Get AI-powered optimization actions.",
  },
  {
    icon: Zap,
    title: "Savings Simulator",
    desc: "Toggle sources, adjust retention, archive tiers — see projected savings and risk in real time.",
  },
  {
    icon: Layers,
    title: "Executive Reports",
    desc: "Auto-generated board-ready reports with cost breakdown, risk quadrants, and compliance impact.",
  },
  {
    icon: Lock,
    title: "Enterprise Security",
    desc: "SOC 2 compliant, row-level security, full audit trail. Your telemetry data never leaves your tenant.",
  },
];

const INTEGRATIONS = [
  "Splunk",
  "Microsoft Sentinel",
  "Elastic",
  "Datadog",
  "CrowdStrike",
  "Palo Alto XSIAM",
];

const STATS = [
  { value: "$14.5M+", label: "Savings identified" },
  { value: "67%", label: "Avg. efficiency gain" },
  { value: "2,400+", label: "Rules optimised" },
  { value: "< 5 min", label: "Time to first insight" },
];

const API_SNIPPET = `curl -X GET https://api.telemetryguard.io/v1/sources \\
  -H "Authorization: Bearer tg_sk_live_..." \\
  -H "Content-Type: application/json"

# Response
{
  "sources": [
    {
      "id": "src_fw01",
      "name": "Firewall Logs",
      "volume_gb": 142,
      "monthly_cost": 8520,
      "ai_value_score": 0.34,
      "optimization": "Archive after 7d"
    }
  ],
  "meta": { "total_spend": 48200, "projected_savings": 14500 }
}`;

/* ------------------------------------------------------------------ */
/*  Component                                                          */
/* ------------------------------------------------------------------ */
export default function Landing() {
  return (
    <PublicLayout>
      {/* Ambient glow blobs */}
      <div className="pointer-events-none fixed inset-0 -z-10">
        <div className="absolute -left-40 -top-40 h-[600px] w-[600px] rounded-full bg-primary/[0.07] blur-[120px]" />
        <div className="absolute -right-40 top-1/3 h-[500px] w-[500px] rounded-full bg-accent/[0.06] blur-[120px]" />
        <div className="absolute bottom-0 left-1/3 h-[400px] w-[400px] rounded-full bg-primary/[0.05] blur-[100px]" />
      </div>

      {/* ── Hero ────────────────────────────────────────────────── */}
      <section className="relative mx-auto max-w-7xl px-6 pb-16 pt-14 md:pt-24">
        <motion.div
          initial="hidden"
          animate="visible"
          variants={stagger}
          className="mx-auto max-w-3xl text-center"
        >
          <motion.div variants={fadeUp} custom={0} className="mb-4 inline-flex items-center gap-2 rounded-full border border-border bg-secondary/50 px-3 py-1 text-xs font-medium text-muted-foreground">
            <Sparkles className="h-3.5 w-3.5 text-accent" />
            API-First Security Telemetry Optimization
          </motion.div>

          <motion.h1
            variants={fadeUp}
            custom={1}
            className="text-3xl font-black leading-[1.1] tracking-tight sm:text-4xl md:text-5xl lg:text-6xl"
          >
            Stop overpaying for{" "}
            <span className="text-gradient-primary">security logs</span>{" "}
            that don't detect threats
          </motion.h1>

          <motion.p
            variants={fadeUp}
            custom={2}
            className="mx-auto mt-4 max-w-2xl text-base leading-relaxed text-muted-foreground sm:text-lg"
          >
            TelemetryGuard uses AI to score every log source against its detection value,
            identify dead rules, and project savings — so your SOC budget goes where it matters.
          </motion.p>

          <motion.div variants={fadeUp} custom={3} className="mt-8 flex flex-col items-center gap-3 sm:flex-row sm:justify-center">
            <Link to="/auth">
              <Button size="lg" className="gap-2 px-8 text-base">
                Start Free <ArrowRight className="h-4 w-4" />
              </Button>
            </Link>
            <a href="#api">
              <Button variant="outline" size="lg" className="gap-2 px-8 text-base border-border text-foreground hover:bg-secondary">
                <Terminal className="h-4 w-4" /> View API Docs
              </Button>
            </a>
          </motion.div>
        </motion.div>

        {/* Stats bar */}
        <motion.div
          initial="hidden"
          whileInView="visible"
          viewport={{ once: true, margin: "-50px" }}
          variants={stagger}
          className="mx-auto mt-14 grid max-w-4xl grid-cols-2 gap-4 md:grid-cols-4"
        >
          {STATS.map((s, i) => (
            <motion.div
              key={s.label}
              variants={fadeUp}
              custom={i}
              className="glass-card rounded-xl px-5 py-4 text-center"
            >
              <div className="text-2xl font-bold text-gradient-primary sm:text-3xl">{s.value}</div>
              <div className="mt-1 text-xs text-muted-foreground">{s.label}</div>
            </motion.div>
          ))}
        </motion.div>
      </section>

      {/* ── Features ────────────────────────────────────────────── */}
      <section id="features" className="border-t border-border/40 bg-secondary/20 py-16">
        <div className="mx-auto max-w-7xl px-6">
          <motion.div
            initial="hidden"
            whileInView="visible"
            viewport={{ once: true, margin: "-80px" }}
            variants={stagger}
            className="mx-auto max-w-2xl text-center"
          >
            <motion.p variants={fadeUp} custom={0} className="text-sm font-semibold uppercase tracking-widest text-accent">
              Platform
            </motion.p>
            <motion.h2 variants={fadeUp} custom={1} className="mt-3 text-3xl font-bold tracking-tight sm:text-4xl">
              Everything you need to{" "}
              <span className="text-gradient-primary">cut telemetry waste</span>
            </motion.h2>
            <motion.p variants={fadeUp} custom={2} className="mt-4 text-muted-foreground">
              Purpose-built for security teams who want maximum detection coverage at minimum cost.
            </motion.p>
          </motion.div>

          <motion.div
            initial="hidden"
            whileInView="visible"
            viewport={{ once: true, margin: "-60px" }}
            variants={stagger}
            className="mt-12 grid gap-4 sm:grid-cols-2 lg:grid-cols-3"
          >
            {FEATURES.map((f, i) => (
              <motion.div
                key={f.title}
                variants={fadeUp}
                custom={i}
                className="glass-card-hover group rounded-xl p-5"
              >
                <div className="mb-4 inline-flex h-10 w-10 items-center justify-center rounded-lg bg-primary/10 text-primary transition-colors group-hover:bg-primary/20">
                  <f.icon className="h-5 w-5" />
                </div>
                <h3 className="text-base font-semibold">{f.title}</h3>
                <p className="mt-2 text-sm leading-relaxed text-muted-foreground">{f.desc}</p>
              </motion.div>
            ))}
          </motion.div>
        </div>
      </section>

      {/* ── API Section ─────────────────────────────────────────── */}
      <section id="api" className="border-t border-border/40 py-16">
        <div className="mx-auto max-w-7xl px-6">
          <div className="grid items-center gap-12 lg:grid-cols-2">
            <motion.div
              initial="hidden"
              whileInView="visible"
              viewport={{ once: true }}
              variants={stagger}
            >
              <motion.div variants={fadeUp} custom={0} className="inline-flex items-center gap-2 rounded-full border border-border bg-secondary/50 px-4 py-1.5 text-xs font-medium text-muted-foreground">
                <Code2 className="h-3.5 w-3.5 text-accent" /> API-First
              </motion.div>
              <motion.h2 variants={fadeUp} custom={1} className="mt-4 text-3xl font-bold tracking-tight sm:text-4xl">
                Built for developers,{" "}
                <span className="text-gradient-primary">loved by SOC teams</span>
              </motion.h2>
              <motion.p variants={fadeUp} custom={2} className="mt-4 max-w-lg text-muted-foreground">
                Every feature available through our REST API. Integrate with your CI/CD, SOAR
                playbooks, or custom dashboards. SDKs for Python, Go, and TypeScript.
              </motion.p>
              <motion.div variants={fadeUp} custom={3} className="mt-8 flex flex-wrap gap-3">
                {["REST API", "Webhooks", "GraphQL", "SDKs"].map((t) => (
                  <span
                    key={t}
                    className="rounded-md border border-border bg-secondary/40 px-3 py-1.5 text-xs font-medium text-foreground"
                  >
                    {t}
                  </span>
                ))}
              </motion.div>
            </motion.div>

            <motion.div
              initial={{ opacity: 0, x: 30 }}
              whileInView={{ opacity: 1, x: 0 }}
              viewport={{ once: true }}
              transition={{ duration: 0.6, ease: [0.22, 1, 0.36, 1] }}
              className="relative"
            >
              <div className="glass-card overflow-hidden rounded-xl">
                <div className="flex items-center gap-2 border-b border-border/60 px-4 py-3">
                  <div className="h-2.5 w-2.5 rounded-full bg-destructive/60" />
                  <div className="h-2.5 w-2.5 rounded-full bg-warning/60" />
                  <div className="h-2.5 w-2.5 rounded-full bg-success/60" />
                  <span className="ml-2 text-xs text-muted-foreground">terminal</span>
                </div>
                <pre className="overflow-x-auto p-5 text-[13px] leading-relaxed">
                  <code className="text-muted-foreground">
                    {API_SNIPPET.split("\n").map((line, i) => (
                      <span key={i} className="block">
                        {line.startsWith("#") ? (
                          <span className="text-muted-foreground/50">{line}</span>
                        ) : line.startsWith("curl") ? (
                          <span>
                            <span className="text-accent">curl</span>
                            {line.slice(4)}
                          </span>
                        ) : line.includes('"') ? (
                          <span>
                            {line.replace(/"([^"]+)"/g, "SPLIT").split("SPLIT").map((part, j) => {
                              const matches = [...line.matchAll(/"([^"]+)"/g)];
                              if (j === 0) return <span key={j}>{part}</span>;
                              return (
                                <span key={j}>
                                  <span className="text-success">"{matches[j-1]?.[1]}"</span>
                                  {part}
                                </span>
                              );
                            })}
                          </span>
                        ) : (
                          line
                        )}
                      </span>
                    ))}
                  </code>
                </pre>
              </div>
              {/* Glow behind terminal */}
              <div className="absolute -inset-4 -z-10 rounded-2xl bg-primary/[0.04] blur-2xl" />
            </motion.div>
          </div>
        </div>
      </section>

      {/* ── Integrations ────────────────────────────────────────── */}
      <section id="integrations" className="border-t border-border/40 bg-secondary/20 py-16">
        <div className="mx-auto max-w-7xl px-6 text-center">
          <motion.div
            initial="hidden"
            whileInView="visible"
            viewport={{ once: true }}
            variants={stagger}
          >
            <motion.p variants={fadeUp} custom={0} className="text-sm font-semibold uppercase tracking-widest text-accent">
              Integrations
            </motion.p>
            <motion.h2 variants={fadeUp} custom={1} className="mt-3 text-3xl font-bold tracking-tight sm:text-4xl">
              Connects to your existing stack
            </motion.h2>
            <motion.p variants={fadeUp} custom={2} className="mt-4 text-muted-foreground">
              Pull data from any SIEM, EDR, or log platform in minutes.
            </motion.p>
          </motion.div>

          <motion.div
            initial="hidden"
            whileInView="visible"
            viewport={{ once: true }}
            variants={stagger}
            className="mt-12 flex flex-wrap items-center justify-center gap-4"
          >
            {INTEGRATIONS.map((name, i) => (
              <motion.div
                key={name}
                variants={fadeUp}
                custom={i}
                className="glass-card flex items-center gap-2.5 rounded-lg px-5 py-3"
              >
                <Database className="h-4 w-4 text-accent" />
                <span className="text-sm font-medium">{name}</span>
              </motion.div>
            ))}
          </motion.div>
        </div>
      </section>

      {/* ── Pricing / CTA ───────────────────────────────────────── */}
      <section id="pricing" className="border-t border-border/40 py-16">
        <div className="mx-auto max-w-7xl px-6">
          <motion.div
            initial="hidden"
            whileInView="visible"
            viewport={{ once: true }}
            variants={stagger}
            className="mx-auto max-w-3xl text-center"
          >
            <motion.h2 variants={fadeUp} custom={0} className="text-3xl font-bold tracking-tight sm:text-4xl">
              Start optimizing in{" "}
              <span className="text-gradient-primary">under 5 minutes</span>
            </motion.h2>
            <motion.p variants={fadeUp} custom={1} className="mt-4 text-lg text-muted-foreground">
              Free tier includes 10 sources, full API access, and AI scoring.
              Scale to enterprise with volume pricing.
            </motion.p>
          </motion.div>

          <motion.div
            initial="hidden"
            whileInView="visible"
            viewport={{ once: true }}
            variants={stagger}
            className="mx-auto mt-12 grid max-w-4xl gap-6 md:grid-cols-3"
          >
            {[
              {
                name: "Starter",
                price: "Free",
                desc: "For small teams getting started",
                features: ["Up to 10 sources", "AI value scoring", "REST API", "Community support"],
                cta: "Get Started",
                highlighted: false,
              },
              {
                name: "Pro",
                price: "$299",
                period: "/mo",
                desc: "For growing security teams",
                features: ["Unlimited sources", "Savings simulator", "Executive reports", "Priority support", "Webhooks & SDKs"],
                cta: "Start Free Trial",
                highlighted: true,
              },
              {
                name: "Enterprise",
                price: "Custom",
                desc: "For large organisations",
                features: ["SSO / SAML", "Dedicated tenant", "Custom integrations", "SLA & onboarding", "Volume pricing"],
                cta: "Contact Sales",
                highlighted: false,
              },
            ].map((plan, i) => (
              <motion.div
                key={plan.name}
                variants={fadeUp}
                custom={i}
                className={`relative rounded-xl border p-6 ${
                  plan.highlighted
                    ? "border-primary/40 bg-primary/[0.06]"
                    : "border-border bg-card/40"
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
                      <ChevronRight className="h-3.5 w-3.5 text-accent" />
                      {f}
                    </li>
                  ))}
                </ul>
                <Link to={plan.name === "Enterprise" ? "/pricing" : plan.name === "Pro" ? "/pricing" : "/auth"} className="mt-6 block">
                  <Button
                    className="w-full"
                    variant={plan.highlighted ? "default" : "outline"}
                  >
                    {plan.cta}
                  </Button>
                </Link>
              </motion.div>
            ))}
          </motion.div>
        </div>
      </section>

    </PublicLayout>
  );
}

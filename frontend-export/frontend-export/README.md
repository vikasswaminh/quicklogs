# TelemetryGuard — Frontend Export

This folder contains **all custom frontend code** for the TelemetryGuard application, extracted for standalone use or porting to another project.

## Tech Stack
- **React 18** + **TypeScript**
- **Vite** (bundler)
- **Tailwind CSS** + **shadcn/ui** (design system)
- **Framer Motion** (animations)
- **Recharts** (charts)
- **React Router v6** (routing)
- **TanStack React Query** (data fetching)
- **Supabase JS** (backend client — swap for your own backend)

## Folder Structure

```
frontend-export/
├── config/                    # Build & style configuration
│   ├── index.css              # Tailwind + CSS variables (design tokens)
│   ├── tailwind.config.ts     # Tailwind theme extension
│   ├── vite.config.ts         # Vite build config
│   ├── index.html             # HTML entry
│   └── vitest.config.ts       # Test config
│
├── app/                       # App shell
│   ├── App.tsx                # Router + providers
│   ├── main.tsx               # React entry point
│   └── utils.ts               # cn() utility
│
├── pages/                     # Route-level pages
│   ├── Landing.tsx            # Public landing page
│   ├── Auth.tsx               # Sign in / sign up / forgot password
│   ├── ResetPassword.tsx      # Password reset flow
│   ├── Pricing.tsx            # Pricing tiers + mock checkout
│   ├── Index.tsx              # Dashboard (protected)
│   ├── LogSourceAnalysis.tsx  # Log source table
│   ├── RulePerformance.tsx    # Detection rule analysis
│   ├── SavingsSimulator.tsx   # Optimization simulator
│   ├── ExecutiveReports.tsx   # Executive summary + pie chart
│   ├── Integrations.tsx       # SIEM provider cards
│   ├── Settings.tsx           # Profile + avatar management
│   └── NotFound.tsx           # 404 page
│
├── components/                # Reusable components
│   ├── layout/
│   │   ├── AppSidebar.tsx     # Dashboard sidebar nav
│   │   ├── DashboardLayout.tsx # Dashboard shell with sidebar
│   │   ├── TopBar.tsx         # Dashboard top bar
│   │   ├── PublicHeader.tsx   # Public pages header
│   │   ├── PublicFooter.tsx   # Public pages footer
│   │   └── PublicLayout.tsx   # Public pages wrapper
│   ├── dashboard/
│   │   ├── KPICard.tsx        # Animated KPI stat card
│   │   ├── SpendChart.tsx     # Line chart (spend over time)
│   │   ├── ExpensiveSourcesChart.tsx  # Bar chart (top sources)
│   │   └── LowValueTable.tsx  # Table of low-value sources
│   ├── onboarding/
│   │   └── OnboardingWizard.tsx # First-time user wizard
│   └── NavLink.tsx            # NavLink wrapper
│
├── hooks/                     # Custom React hooks
│   ├── use-auth.tsx           # Auth state (Supabase)
│   ├── use-data.ts            # Data fetching hooks (React Query)
│   ├── use-sidebar-state.tsx  # Sidebar collapse context
│   ├── use-mobile.tsx         # Mobile breakpoint detector
│   └── use-toast.ts           # Toast notification system
│
└── data/                      # Mock / seed data
    ├── mock-data.ts           # Static mock data
    └── seed-data.ts           # DB seeding function
```

## How to Use

1. Copy this folder into a new Vite + React project
2. Install dependencies: `npm install react react-dom react-router-dom @tanstack/react-query framer-motion recharts @supabase/supabase-js`
3. Install shadcn/ui components (or copy from your existing project)
4. Update `use-auth.tsx` and `use-data.ts` to point to your backend
5. Update import paths as needed (this export uses `@/` aliases)

## Design Tokens

All colors use CSS custom properties (HSL format) defined in `config/index.css`. The dark theme is the default. Key tokens:

- `--primary`: Purple (243 75% 59%)
- `--accent`: Cyan (188 85% 53%)
- `--success`: Green (142 71% 45%)
- `--warning`: Orange (38 92% 50%)
- `--destructive`: Red (0 72% 51%)

## Notes

- The `use-toast.ts` hook and toast UI components are from shadcn/ui
- The `components/ui/` folder (shadcn components) is NOT included — install via `npx shadcn@latest add`
- Backend integration uses Supabase client — replace with your own API layer

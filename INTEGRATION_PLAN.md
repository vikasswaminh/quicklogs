# Frontend Design Integration Plan

## Source: frontend-export → Current frontend/

---

## Phase 1: Theme & Global Styles (15 min)

### Files to Create/Modify:

1. **Create** `frontend/src/styles/theme.css`
   - Dark theme color variables (HSL)
   - Glassmorphism utilities (.glass-card, .glass-card-hover)
   - Glow effects (.glow-primary, .glow-accent)
   - Lato font import
   - Custom animations

2. **Update** `frontend/tailwind.config.js`
   - Add custom colors matching theme.css
   - Add fontFamily: Lato
   - Add custom animations (counter-up, fade-in)

3. **Update** `frontend/src/index.css`
   - Replace content with import of theme.css

---

## Phase 2: Utility Functions (5 min)

### Create `frontend/src/lib/utils.ts`:
```typescript
import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}
```

**Install dependencies:**
```bash
npm install clsx tailwind-merge
```

---

## Phase 3: KPICard Component (15 min)

### Create `frontend/src/components/KPICard.tsx`:

**Features to port from frontend-export:**
- Animated counter (counts up from 0)
- Glassmorphism card styling
- Accent color variants (primary, success, warning, destructive)
- Trend indicator (up/down arrow with percentage)
- Icon container with colored background
- Framer Motion entrance animation

**Props:**
```typescript
interface KPICardProps {
  title: string;
  value: number;
  prefix?: string;
  suffix?: string;
  change?: number;        // percentage change
  changeLabel?: string;   // e.g., "vs last month"
  icon: React.ReactNode;
  accentColor: "primary" | "success" | "warning" | "destructive";
}
```

---

## Phase 4: Layout Components (20 min)

### Update `frontend/src/components/Layout.tsx`:

**Changes:**
- Apply dark theme background
- Use glass-card for sidebar
- Add glow effect to active nav items
- Use HSL color variables

### Create `frontend/src/components/TopBar.tsx` (optional):
- Glassmorphism header
- Mobile menu toggle
- User profile section

---

## Phase 5: Dashboard Page (20 min)

### Update `frontend/src/pages/Dashboard.tsx`:

**Current → New:**

| Current | New Component |
|---------|--------------|
| MetricCard | **KPICard** with animations |
| Simple divs | **glass-card** containers |
| No animations | **Framer Motion** staggered entrance |
| Static numbers | **Animated counters** |
| Light theme | **Dark theme** |

**Install dependencies:**
```bash
npm install framer-motion
```

---

## Phase 6: Chart Styling (10 min)

### Update charts in Dashboard:

**Changes:**
- Dark background for charts
- Grid lines: `stroke="hsl(217, 30%, 20%)"`
- Axis text: `stroke="hsl(215, 20%, 55%)"`
- Tooltip: Dark theme with glass effect
- Line colors: Primary (purple) + Accent (cyan)

---

## Phase 7: Table Styling (10 min)

### Update `frontend/src/components/IncidentTable.tsx`:

**Changes:**
- Dark background
- Glass-card container
- Hover states with opacity change
- Border color: `hsl(217, 30%, 20%)`

---

## File Mapping

| Source (frontend-export) | Destination (frontend) |
|-------------------------|----------------------|
| `config/index.css` | `src/styles/theme.css` |
| `config/tailwind.config.ts` | `tailwind.config.js` |
| `app/utils.ts` | `src/lib/utils.ts` |
| `components/dashboard/KPICard.tsx` | `src/components/KPICard.tsx` |
| `components/layout/DashboardLayout.tsx` | `src/components/Layout.tsx` |
| `components/layout/TopBar.tsx` | `src/components/TopBar.tsx` (optional) |
| `pages/Index.tsx` | `src/pages/Dashboard.tsx` |

---

## Dependencies to Add

```bash
# Core utilities
npm install clsx tailwind-merge

# Animations
npm install framer-motion

# Icons (already have lucide-react)
# Charts (already have recharts)
```

---

## Color Mapping Guide

| Semantic | frontend-export | Your Usage |
|----------|----------------|-----------|
| Primary | `hsl(243, 75%, 59%)` | Primary buttons, active states |
| Accent | `hsl(188, 85%, 53%)` | Success, positive trends |
| Success | `hsl(142, 71%, 45%)` | Good status, savings |
| Warning | `hsl(38, 92%, 50%)` | Caution, medium risk |
| Destructive | `hsl(0, 72%, 51%)` | Errors, high risk, critical |
| Background | `hsl(216, 58%, 8%)` | Page background |
| Card | `hsl(217, 45%, 12%)` | Card backgrounds |
| Muted | `hsl(215, 20%, 55%)` | Secondary text |

---

## Implementation Priority

1. **P0 (Must have):**
   - theme.css (dark theme + glass cards)
   - KPICard component
   - Dashboard page update

2. **P1 (Should have):**
   - Layout with glass sidebar
   - Chart dark theme styling
   - Animation polish

3. **P2 (Nice to have):**
   - TopBar component
   - Onboarding wizard
   - Advanced animations

---

## Visual Preview

### Before (Current)
```
┌─────────────────────────────┐
│  Light gray background      │
│  ┌─────────┐ ┌─────────┐   │
│  │ Card    │ │ Card    │   │  ← Simple white cards
│  │ 1,234   │ │ 5,678   │   │  ← Static numbers
│  └─────────┘ └─────────┘   │
└─────────────────────────────┘
```

### After (With frontend-export design)
```
┌─────────────────────────────┐
│  Dark navy background       │
│  ╔═════════╗ ╔═════════╗   │
│  ║ ┌─────┐ ║ ║ ┌─────┐ ║   │  ← Glass cards with blur
│  ║ │ICON │ ║ ║ │ICON │ ║   │
│  ║ └─────┘ ║ ║ └─────┘ ║   │
│  ║ 1,234 ↑ ║ ║ 5,678 ↑ ║   │  ← Animated counters + trends
│  ╚═════════╝ ╚═════════╝   │
└─────────────────────────────┘
```

---

## Testing Checklist

- [ ] Dark theme renders correctly
- [ ] Glass cards have blur effect
- [ ] KPICard animates on load
- [ ] Counter animation works
- [ ] Colors match design system
- [ ] Charts have dark theme
- [ ] Responsive layout works
- [ ] No console errors

---

**Estimated Time: 1-1.5 hours**  
**Risk: Low** (adding new components, not modifying existing logic)

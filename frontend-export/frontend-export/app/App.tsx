import { Toaster } from "@/components/ui/toaster";
import { Toaster as Sonner } from "@/components/ui/sonner";
import { TooltipProvider } from "@/components/ui/tooltip";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { BrowserRouter, Routes, Route, Navigate } from "react-router-dom";
import { SidebarProvider } from "@/hooks/use-sidebar-state";
import { useAuth } from "@/hooks/use-auth";
import { useEffect, useState } from "react";
import { seedUserData } from "@/lib/seed-data";
import { Loader2 } from "lucide-react";
import { useQueryClient } from "@tanstack/react-query";
import Landing from "./pages/Landing";
import Index from "./pages/Index";
import LogSourceAnalysis from "./pages/LogSourceAnalysis";
import RulePerformance from "./pages/RulePerformance";
import SavingsSimulator from "./pages/SavingsSimulator";
import ExecutiveReports from "./pages/ExecutiveReports";
import Integrations from "./pages/Integrations";
import Auth from "./pages/Auth";
import ResetPassword from "./pages/ResetPassword";
import NotFound from "./pages/NotFound";
import Settings from "./pages/Settings";
import Pricing from "./pages/Pricing";

const queryClient = new QueryClient();

function ProtectedRoute({ children }: { children: React.ReactNode }) {
  const { user, loading } = useAuth();
  const qc = useQueryClient();
  const [seeding, setSeeding] = useState(false);

  useEffect(() => {
    if (user) {
      setSeeding(true);
      seedUserData(user.id).then((seeded) => {
        if (seeded) {
          qc.invalidateQueries();
        }
        setSeeding(false);
      });
    }
  }, [user, qc]);

  if (loading || seeding) {
    return (
      <div className="flex min-h-screen items-center justify-center bg-background">
        <Loader2 className="h-8 w-8 animate-spin text-primary" />
      </div>
    );
  }

  if (!user) return <Navigate to="/auth" replace />;

  return <>{children}</>;
}

const AppRoutes = () => (
  <BrowserRouter>
    <Routes>
      <Route path="/" element={<Landing />} />
      <Route path="/auth" element={<Auth />} />
      <Route path="/pricing" element={<Pricing />} />
      <Route path="/reset-password" element={<ResetPassword />} />
      <Route path="/dashboard" element={<ProtectedRoute><Index /></ProtectedRoute>} />
      <Route path="/log-sources" element={<ProtectedRoute><LogSourceAnalysis /></ProtectedRoute>} />
      <Route path="/rules" element={<ProtectedRoute><RulePerformance /></ProtectedRoute>} />
      <Route path="/simulator" element={<ProtectedRoute><SavingsSimulator /></ProtectedRoute>} />
      <Route path="/reports" element={<ProtectedRoute><ExecutiveReports /></ProtectedRoute>} />
      <Route path="/integrations" element={<ProtectedRoute><Integrations /></ProtectedRoute>} />
      <Route path="/settings" element={<ProtectedRoute><Settings /></ProtectedRoute>} />
      <Route path="*" element={<NotFound />} />
    </Routes>
  </BrowserRouter>
);

const App = () => (
  <QueryClientProvider client={queryClient}>
    <TooltipProvider>
      <SidebarProvider>
        <Toaster />
        <Sonner />
        <AppRoutes />
      </SidebarProvider>
    </TooltipProvider>
  </QueryClientProvider>
);

export default App;

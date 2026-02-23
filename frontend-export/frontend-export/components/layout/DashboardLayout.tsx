import { AppSidebar } from "./AppSidebar";
import { TopBar } from "./TopBar";
import { useSidebarState } from "@/hooks/use-sidebar-state";
import { cn } from "@/lib/utils";
import { Menu } from "lucide-react";
import { useState } from "react";

export function DashboardLayout({ children }: { children: React.ReactNode }) {
  const { collapsed } = useSidebarState();
  const [mobileOpen, setMobileOpen] = useState(false);

  return (
    <div className="flex min-h-screen w-full">
      {/* Mobile overlay */}
      {mobileOpen && (
        <div
          className="fixed inset-0 z-40 bg-background/60 backdrop-blur-sm md:hidden"
          onClick={() => setMobileOpen(false)}
        />
      )}

      {/* Sidebar – always visible on md+, slide-in drawer on mobile */}
      <div
        className={cn(
          "fixed left-0 top-0 z-50 transition-transform duration-300 md:translate-x-0",
          mobileOpen ? "translate-x-0" : "-translate-x-full md:translate-x-0"
        )}
      >
        <AppSidebar onNavigate={() => setMobileOpen(false)} />
      </div>

      <div
        className={cn(
          "flex flex-1 flex-col transition-all duration-300",
          "pl-0 md:pl-60",
          collapsed && "md:pl-16"
        )}
      >
        <TopBar
          onMobileMenuToggle={() => setMobileOpen(!mobileOpen)}
        />
        <main className="flex-1 overflow-x-auto p-3 sm:p-4">{children}</main>
      </div>
    </div>
  );
}

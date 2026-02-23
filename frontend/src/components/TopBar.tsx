import { Menu, Bell, User } from "lucide-react";
import { cn } from "@/lib/utils";

interface TopBarProps {
  onMobileMenuToggle?: () => void;
  className?: string;
}

export function TopBar({ onMobileMenuToggle, className }: TopBarProps) {
  return (
    <header
      className={cn(
        "sticky top-0 z-30 flex h-16 items-center justify-between gap-4",
        "border-b border-border/50 bg-background/80 backdrop-blur-md px-4 sm:px-6",
        className
      )}
    >
      <div className="flex items-center gap-4">
        <button
          onClick={onMobileMenuToggle}
          className="rounded-lg p-2 text-muted-foreground hover:bg-muted hover:text-foreground md:hidden"
        >
          <Menu className="h-5 w-5" />
        </button>
        <div className="hidden md:block">
          <h1 className="text-lg font-semibold text-foreground">EdgeAI Telemetry</h1>
          <p className="text-xs text-muted-foreground">Real-time security monitoring</p>
        </div>
      </div>

      <div className="flex items-center gap-2">
        <button className="relative rounded-lg p-2 text-muted-foreground hover:bg-muted hover:text-foreground">
          <Bell className="h-5 w-5" />
          <span className="absolute right-1.5 top-1.5 h-2 w-2 rounded-full bg-primary" />
        </button>
        <button className="flex items-center gap-2 rounded-lg p-2 text-muted-foreground hover:bg-muted hover:text-foreground">
          <div className="flex h-8 w-8 items-center justify-center rounded-full bg-primary/10 text-primary">
            <User className="h-4 w-4" />
          </div>
        </button>
      </div>
    </header>
  );
}

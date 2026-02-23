import { Activity } from "lucide-react";

export function PublicFooter() {
  return (
    <footer className="border-t border-border/40 bg-secondary/10 py-8">
      <div className="mx-auto flex max-w-7xl flex-col items-center justify-between gap-6 px-6 md:flex-row">
        <div className="flex items-center gap-2.5">
          <div className="flex h-7 w-7 items-center justify-center rounded-md bg-primary">
            <Activity className="h-3.5 w-3.5 text-primary-foreground" />
          </div>
          <span className="text-sm font-semibold">TelemetryGuard</span>
        </div>
        <p className="text-xs text-muted-foreground">
          © {new Date().getFullYear()} TelemetryGuard. All rights reserved.
        </p>
        <div className="flex gap-6 text-xs text-muted-foreground">
          <a href="#" className="transition-colors hover:text-foreground">Privacy</a>
          <a href="#" className="transition-colors hover:text-foreground">Terms</a>
          <a href="#" className="transition-colors hover:text-foreground">Status</a>
        </div>
      </div>
    </footer>
  );
}

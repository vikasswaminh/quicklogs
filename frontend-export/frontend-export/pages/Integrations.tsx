import { useState } from "react";
import { DashboardLayout } from "@/components/layout/DashboardLayout";
import { motion } from "framer-motion";
import { Check, Plus, Loader2, ExternalLink, X, AlertCircle } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useToast } from "@/hooks/use-toast";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Badge } from "@/components/ui/badge";

interface Provider {
  name: string;
  logo: string;
  color: string;
  status: "connected" | "available";
  description: string;
  docsUrl: string;
  fields: { key: string; label: string; placeholder: string; sensitive?: boolean }[];
}

const integrationProviders: Provider[] = [
  {
    name: "Splunk",
    logo: "S",
    color: "hsl(142, 71%, 45%)",
    status: "connected",
    description: "Ingest telemetry metadata via Splunk's HTTP Event Collector (HEC) API.",
    docsUrl: "https://docs.splunk.com/Documentation/Splunk/latest/Data/UsetheHTTPEventCollector",
    fields: [
      { key: "hec_url", label: "HEC Endpoint", placeholder: "https://input-prd.splunkcloud.com:8088" },
      { key: "hec_token", label: "HEC Token", placeholder: "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx", sensitive: true },
      { key: "index", label: "Index", placeholder: "main" },
    ],
  },
  {
    name: "Microsoft Sentinel",
    logo: "MS",
    color: "hsl(207, 90%, 54%)",
    status: "available",
    description: "Connect via Azure Log Analytics workspace to ingest Sentinel detection data.",
    docsUrl: "https://learn.microsoft.com/en-us/azure/sentinel/",
    fields: [
      { key: "workspace_id", label: "Workspace ID", placeholder: "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx" },
      { key: "shared_key", label: "Primary Key", placeholder: "your-shared-key", sensitive: true },
    ],
  },
  {
    name: "Elastic Security",
    logo: "E",
    color: "hsl(38, 92%, 50%)",
    status: "available",
    description: "Pull detection rules and alert data from Elastic Security's REST API.",
    docsUrl: "https://www.elastic.co/guide/en/security/current/index.html",
    fields: [
      { key: "cloud_id", label: "Cloud ID", placeholder: "deployment:region:id" },
      { key: "api_key", label: "API Key", placeholder: "base64-encoded-api-key", sensitive: true },
    ],
  },
  {
    name: "Datadog",
    logo: "D",
    color: "hsl(270, 60%, 55%)",
    status: "available",
    description: "Sync log usage and pipeline metrics from Datadog's API.",
    docsUrl: "https://docs.datadoghq.com/api/latest/",
    fields: [
      { key: "api_key", label: "API Key", placeholder: "your-datadog-api-key", sensitive: true },
      { key: "app_key", label: "Application Key", placeholder: "your-app-key", sensitive: true },
      { key: "site", label: "Site", placeholder: "datadoghq.com" },
    ],
  },
  {
    name: "CrowdStrike",
    logo: "CS",
    color: "hsl(0, 72%, 51%)",
    status: "available",
    description: "Ingest endpoint telemetry from CrowdStrike Falcon API.",
    docsUrl: "https://falcon.crowdstrike.com/documentation",
    fields: [
      { key: "client_id", label: "Client ID", placeholder: "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx" },
      { key: "client_secret", label: "Client Secret", placeholder: "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx", sensitive: true },
    ],
  },
  {
    name: "Palo Alto XSIAM",
    logo: "PA",
    color: "hsl(200, 70%, 45%)",
    status: "available",
    description: "Connect to Palo Alto's XSIAM for XDR telemetry data.",
    docsUrl: "https://docs-cortex.paloaltonetworks.com/",
    fields: [
      { key: "api_url", label: "API URL", placeholder: "https://api-xsiam.paloaltonetworks.com" },
      { key: "api_key", label: "API Key", placeholder: "your-xsiam-api-key", sensitive: true },
    ],
  },
];

const Integrations = () => {
  const { toast } = useToast();
  const [providers, setProviders] = useState(integrationProviders);
  const [connectingProvider, setConnectingProvider] = useState<Provider | null>(null);
  const [formValues, setFormValues] = useState<Record<string, string>>({});
  const [testing, setTesting] = useState(false);
  const [testResult, setTestResult] = useState<"success" | "error" | null>(null);

  const openConnect = (provider: Provider) => {
    setConnectingProvider(provider);
    setFormValues({});
    setTestResult(null);
  };

  const handleTestConnection = async () => {
    setTesting(true);
    setTestResult(null);
    // Simulate API test
    await new Promise((r) => setTimeout(r, 1500));
    const hasAllFields = connectingProvider?.fields.every((f) => formValues[f.key]?.trim());
    setTestResult(hasAllFields ? "success" : "error");
    setTesting(false);
  };

  const handleSaveConnection = () => {
    if (!connectingProvider) return;
    setProviders((prev) =>
      prev.map((p) => p.name === connectingProvider.name ? { ...p, status: "connected" as const } : p)
    );
    setConnectingProvider(null);
    toast({
      title: `${connectingProvider.name} connected!`,
      description: "Telemetry data will begin syncing shortly.",
    });
  };

  const handleDisconnect = (name: string) => {
    setProviders((prev) =>
      prev.map((p) => p.name === name ? { ...p, status: "available" as const } : p)
    );
    toast({ title: `${name} disconnected` });
  };

  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div>
          <h1 className="text-2xl font-bold text-foreground">Integrations</h1>
          <p className="text-sm text-muted-foreground">
            Connect your SIEM and observability platforms to ingest live telemetry data
          </p>
        </div>

        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
          {providers.map((provider, i) => (
            <motion.div
              key={provider.name}
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ delay: i * 0.07 }}
              className="glass-card-hover rounded-xl p-6 flex flex-col gap-4"
            >
              <div className="flex items-start justify-between">
                <div
                  className="flex h-12 w-12 items-center justify-center rounded-xl text-sm font-bold"
                  style={{ backgroundColor: `${provider.color}20`, color: provider.color }}
                >
                  {provider.logo}
                </div>
                {provider.status === "connected" && (
                  <Badge variant="secondary" className="gap-1 text-xs bg-success/10 text-success border-success/20">
                    <Check className="h-3 w-3" /> Connected
                  </Badge>
                )}
              </div>
              <div>
                <h3 className="text-sm font-semibold text-foreground">{provider.name}</h3>
                <p className="mt-1 text-xs text-muted-foreground leading-relaxed">{provider.description}</p>
              </div>
              <div className="mt-auto flex gap-2">
                {provider.status === "connected" ? (
                  <>
                    <Button variant="outline" size="sm" className="flex-1" onClick={() => openConnect(provider)}>
                      Configure
                    </Button>
                    <Button variant="ghost" size="sm" className="text-destructive hover:text-destructive" onClick={() => handleDisconnect(provider.name)}>
                      <X className="h-3.5 w-3.5" />
                    </Button>
                  </>
                ) : (
                  <Button variant="outline" size="sm" className="gap-1.5 w-full" onClick={() => openConnect(provider)}>
                    <Plus className="h-3.5 w-3.5" /> Connect
                  </Button>
                )}
              </div>
            </motion.div>
          ))}
        </div>
      </div>

      {/* Connection Dialog */}
      <Dialog open={!!connectingProvider} onOpenChange={(o) => !o && setConnectingProvider(null)}>
        <DialogContent className="sm:max-w-lg">
          <DialogHeader>
            <DialogTitle className="flex items-center gap-2">
              {connectingProvider && (
                <div
                  className="flex h-8 w-8 items-center justify-center rounded-lg text-xs font-bold"
                  style={{ backgroundColor: `${connectingProvider.color}20`, color: connectingProvider.color }}
                >
                  {connectingProvider.logo}
                </div>
              )}
              Connect {connectingProvider?.name}
            </DialogTitle>
            <DialogDescription>{connectingProvider?.description}</DialogDescription>
          </DialogHeader>

          <div className="space-y-4 pt-2">
            {connectingProvider?.fields.map((field) => (
              <div key={field.key} className="space-y-2">
                <Label>{field.label}</Label>
                <Input
                  type={field.sensitive ? "password" : "text"}
                  placeholder={field.placeholder}
                  value={formValues[field.key] ?? ""}
                  onChange={(e) => setFormValues((prev) => ({ ...prev, [field.key]: e.target.value }))}
                />
              </div>
            ))}

            {testResult === "success" && (
              <div className="flex items-center gap-2 rounded-lg border border-success/30 bg-success/10 p-3 text-sm text-success">
                <Check className="h-4 w-4" /> Connection test passed!
              </div>
            )}
            {testResult === "error" && (
              <div className="flex items-center gap-2 rounded-lg border border-destructive/30 bg-destructive/10 p-3 text-sm text-destructive">
                <AlertCircle className="h-4 w-4" /> Connection test failed — check credentials
              </div>
            )}

            <div className="flex gap-2">
              <Button variant="outline" className="flex-1 gap-2" onClick={handleTestConnection} disabled={testing}>
                {testing ? <Loader2 className="h-4 w-4 animate-spin" /> : null}
                Test Connection
              </Button>
              <Button className="flex-1" onClick={handleSaveConnection} disabled={testResult !== "success"}>
                Save & Connect
              </Button>
            </div>

            <a
              href={connectingProvider?.docsUrl}
              target="_blank"
              rel="noopener noreferrer"
              className="flex items-center justify-center gap-1.5 text-xs text-muted-foreground hover:text-foreground transition-colors"
            >
              <ExternalLink className="h-3 w-3" /> View documentation
            </a>
          </div>
        </DialogContent>
      </Dialog>
    </DashboardLayout>
  );
};

export default Integrations;

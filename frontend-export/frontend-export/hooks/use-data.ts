import { useQuery } from "@tanstack/react-query";
import { supabase } from "@/integrations/supabase/client";

export function useTelemetrySources(userId: string | undefined) {
  return useQuery({
    queryKey: ["telemetry_sources", userId],
    queryFn: async () => {
      const { data, error } = await supabase
        .from("telemetry_sources")
        .select("*")
        .order("monthly_cost", { ascending: false });
      if (error) throw error;
      return data;
    },
    enabled: !!userId,
  });
}

export function useDetectionRules(userId: string | undefined) {
  return useQuery({
    queryKey: ["detection_rules", userId],
    queryFn: async () => {
      const { data, error } = await supabase
        .from("detection_rules")
        .select("*")
        .order("cost_impact", { ascending: false });
      if (error) throw error;
      return data;
    },
    enabled: !!userId,
  });
}

export function useSpendHistory(userId: string | undefined) {
  return useQuery({
    queryKey: ["spend_history", userId],
    queryFn: async () => {
      const { data, error } = await supabase
        .from("spend_history")
        .select("*")
        .order("month", { ascending: true });
      if (error) throw error;
      return data;
    },
    enabled: !!userId,
  });
}

export function useSavedSimulations(userId: string | undefined) {
  return useQuery({
    queryKey: ["saved_simulations", userId],
    queryFn: async () => {
      const { data, error } = await supabase
        .from("saved_simulations")
        .select("*")
        .order("created_at", { ascending: false });
      if (error) throw error;
      return data;
    },
    enabled: !!userId,
  });
}

export function useProfile(userId: string | undefined) {
  return useQuery({
    queryKey: ["profile", userId],
    queryFn: async () => {
      const { data, error } = await supabase
        .from("profiles")
        .select("*")
        .eq("user_id", userId!)
        .maybeSingle();
      if (error) throw error;
      return data;
    },
    enabled: !!userId,
  });
}

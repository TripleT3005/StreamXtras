import { type AlertType, isAlertType, isSubTier, type SubTier } from "./alerts.ts";
import { subscribeToCompanionState } from "./companion-events.ts";
import { fetchJson } from "./http.ts";
import { asArray, isRecord } from "./json.ts";

// Types
export interface RecentEntry {
  readonly type: AlertType;
  readonly userName: string;
  readonly amount: number;
  readonly tier: SubTier | null;
  readonly message: string;
}

export interface TwitchGoal {
  readonly id: string;
  readonly type: string;
  readonly description: string;
  readonly current: number;
  readonly target: number;
}

export interface StreamStats {
  readonly followers: number | null;
  readonly subscribers: number | null;
  readonly subPoints: number | null;
  readonly goals: readonly TwitchGoal[];
  readonly recent: ReadonlyMap<AlertType, readonly RecentEntry[]>;
}

// Parsing
export function parseStats(data: unknown): StreamStats {
  const source = isRecord(data) ? data : {};
  const recent = new Map<AlertType, RecentEntry[]>();
  if (isRecord(source["recent"])) {
    for (const [type, entries] of Object.entries(source["recent"])) {
      if (isAlertType(type)) {
        recent.set(
          type,
          asArray(entries).flatMap((entry) => parseEntry(type, entry)),
        );
      }
    }
  }
  return {
    followers: count(source["followers"]),
    subscribers: count(source["subscribers"]),
    subPoints: count(source["subPoints"]),
    goals: asArray(source["goals"]).flatMap(parseGoal),
    recent,
  };
}

function parseGoal(goal: unknown): TwitchGoal[] {
  if (!isRecord(goal) || typeof goal["id"] !== "string" || typeof goal["type"] !== "string") {
    return [];
  }
  const current = count(goal["current"]);
  const target = count(goal["target"]);
  if (current === null || target === null || target === 0) {
    return [];
  }
  const description = typeof goal["description"] === "string" ? goal["description"] : "";
  return [{ id: goal["id"], type: goal["type"], description, current, target }];
}

function parseEntry(type: AlertType, entry: unknown): RecentEntry[] {
  if (!isRecord(entry) || typeof entry["userName"] !== "string" || entry["userName"] === "") {
    return [];
  }
  return [{ type, userName: entry["userName"], amount: count(entry["amount"]) ?? 0, tier: isSubTier(entry["tier"]) ? entry["tier"] : null, message: "" }];
}

function count(value: unknown): number | null {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= 0 ? value : null;
}

// Loading
export async function fetchStats(): Promise<StreamStats> {
  return (await requestStats()) ?? parseStats(null);
}

export function subscribeToStats(listener: (stats: StreamStats) => void): () => void {
  return subscribeToCompanionState("stats", parseStats, requestStats, listener);
}

async function requestStats(): Promise<StreamStats | null> {
  try {
    const data = await fetchJson("/api/stats");
    return data === null ? null : parseStats(data);
  } catch (error: unknown) {
    console.error("Loading the stream stats failed", error);
    return null;
  }
}

import { invoke } from "@tauri-apps/api/core";
import { demoProfile } from "../data/mock.ts";
import type {
  ChampionMasteryItem,
  ProfileChampionStat,
  ProfileModeFilter,
  ProfileRank,
  ProfileRoleStat,
  ProfileSummary,
  RecentGame,
} from "../data/types.ts";

export type ProfileMatch = {
  id: string;
  gameId?: number;
  championId: number;
  champion: string;
  result: RecentGame["result"];
  mode: string;
  queueId?: number;
  role: string | null;
  champLevel?: number;
  kills: number;
  deaths: number;
  assists: number;
  cs: number;
  gold?: number;
  damage?: number;
  damageTaken?: number;
  damageMitigated?: number;
  totalHeal?: number;
  turretDamage?: number;
  objectiveDamage?: number;
  physicalDamage?: number;
  magicDamage?: number;
  trueDamage?: number;
  visionScore?: number;
  wardsPlaced?: number;
  wardsKilled?: number;
  controlWards?: number;
  ccTime?: number;
  doubleKills?: number;
  tripleKills?: number;
  quadraKills?: number;
  pentaKills?: number;
  largestMultiKill?: number;
  largestKillingSpree?: number;
  firstBlood?: boolean;
  items?: number[];
  trinket?: number;
  spell1Id?: number;
  spell2Id?: number;
  perkPrimaryId?: number;
  perkSubStyle?: number;
  augments?: number[];
  durationSeconds: number;
  playedAtMs: number;
};

export type NativeProfile = {
  summoner: Omit<ProfileSummary["summoner"], "avatarLabel" | "avatarUrl"> & { iconPath: string | null };
  rank: ProfileRank | null;
  ranks?: ProfileRank[];
  matches: ProfileMatch[] | null;
  mastery?: ChampionMasteryItem[];
  assets: Omit<ProfileSummary["assets"], "favorites">;
  warnings: string[];
  updatedAtMs: number;
};

const COLORS = ["#7bcfb0", "#8f9ee9", "#d99bca", "#e0b476", "#8eb7d9"];

export function matchesModeFilter(
  game: { queueId?: number; mode: string },
  filter: ProfileModeFilter,
): boolean {
  if (filter === "all") return true;
  const qid = game.queueId ?? 0;
  const mode = game.mode || "";
  const isRanked = qid === 420 || qid === 440 || mode.includes("排位");
  const isHextech = qid === 2400 || mode.includes("海克斯");
  const isAram = !isHextech && (qid === 450 || mode.includes("大乱斗"));
  if (filter === "ranked") return isRanked;
  if (filter === "aram") return isAram;
  if (filter === "hextech") return isHextech;
  return !isRanked && !isAram && !isHextech;
}

function winRate(matches: Array<{ result: RecentGame["result"] }>): number | null {
  return matches.length ? Math.round(matches.filter((game) => game.result === "win").length / matches.length * 100) : null;
}

function averageKda(matches: Array<{ kills: number; deaths: number; assists: number }>): number | null {
  return matches.length
    ? matches.reduce((sum, game) => sum + (game.kills + game.assists) / Math.max(game.deaths, 1), 0) / matches.length
    : null;
}

function mostPlayedRole(matches: Array<{ role?: string | null }>): ProfileSummary["preferredRole"] {
  const counts = new Map<string, number>();
  let sampleSize = 0;
  for (const game of matches) {
    if (!game.role) continue;
    counts.set(game.role, (counts.get(game.role) ?? 0) + 1);
    sampleSize += 1;
  }
  const role = [...counts].sort((first, second) => second[1] - first[1])[0];
  return role ? { name: role[0], share: Math.round(role[1] / sampleSize * 100), sampleSize } : null;
}

function computeRoleBreakdown(matches: Array<{ role?: string | null; result: RecentGame["result"] }>): ProfileRoleStat[] {
  const grouped = new Map<string, Array<{ result: RecentGame["result"] }>>();
  let total = 0;
  for (const g of matches) {
    if (!g.role) continue;
    const list = grouped.get(g.role) ?? [];
    list.push(g);
    grouped.set(g.role, list);
    total += 1;
  }
  if (!total) return [];
  return [...grouped]
    .sort((a, b) => b[1].length - a[1].length)
    .map(([name, list]) => ({
      name,
      games: list.length,
      share: Math.round((list.length / total) * 100),
      winRate: winRate(list) ?? 0,
    }));
}

function playedAt(timestamp: number, now: number): string {
  const minutes = Math.max(0, Math.floor((now - timestamp) / 60_000));
  if (minutes < 1) return "刚刚";
  if (minutes < 60) return `${minutes} 分钟前`;
  if (minutes < 24 * 60) return `${Math.floor(minutes / 60)} 小时前`;
  return new Intl.DateTimeFormat("zh-CN", { month: "numeric", day: "numeric" }).format(timestamp);
}

function toRecentGame(game: ProfileMatch, now: number): RecentGame {
  const mins = Math.max(1, game.durationSeconds / 60);
  const kdaRatio = Math.round(((game.kills + game.assists) / Math.max(game.deaths, 1)) * 10) / 10;
  return {
    id: game.id,
    gameId: game.gameId,
    championId: game.championId,
    champion: game.champion,
    championShort: Array.from(game.champion).slice(0, 2).join(""),
    result: game.result,
    mode: game.mode,
    queueId: game.queueId ?? 0,
    role: game.role,
    champLevel: game.champLevel ?? 0,
    kda: `${game.kills} / ${game.deaths} / ${game.assists}`,
    kills: game.kills,
    deaths: game.deaths,
    assists: game.assists,
    kdaRatio,
    cs: game.cs,
    csPerMin: Math.round((game.cs / mins) * 10) / 10,
    gold: game.gold ?? 0,
    damage: game.damage ?? 0,
    damageTaken: game.damageTaken ?? 0,
    damageMitigated: game.damageMitigated ?? 0,
    totalHeal: game.totalHeal ?? 0,
    turretDamage: game.turretDamage ?? 0,
    objectiveDamage: game.objectiveDamage ?? 0,
    physicalDamage: game.physicalDamage ?? 0,
    magicDamage: game.magicDamage ?? 0,
    trueDamage: game.trueDamage ?? 0,
    visionScore: game.visionScore ?? 0,
    wardsPlaced: game.wardsPlaced ?? 0,
    wardsKilled: game.wardsKilled ?? 0,
    controlWards: game.controlWards ?? 0,
    ccTime: game.ccTime ?? 0,
    doubleKills: game.doubleKills ?? 0,
    tripleKills: game.tripleKills ?? 0,
    quadraKills: game.quadraKills ?? 0,
    pentaKills: game.pentaKills ?? 0,
    largestMultiKill: game.largestMultiKill ?? 0,
    largestKillingSpree: game.largestKillingSpree ?? 0,
    firstBlood: Boolean(game.firstBlood),
    items: game.items ?? [],
    trinket: game.trinket ?? 0,
    spell1Id: game.spell1Id ?? 0,
    spell2Id: game.spell2Id ?? 0,
    perkPrimaryId: game.perkPrimaryId ?? 0,
    perkSubStyle: game.perkSubStyle ?? 0,
    augments: game.augments ?? [],
    duration: `${Math.floor(game.durationSeconds / 60)}:${String(game.durationSeconds % 60).padStart(2, "0")}`,
    durationSeconds: game.durationSeconds,
    playedAt: playedAt(game.playedAtMs, now),
    playedAtMs: game.playedAtMs,
  };
}

function summarizeGames(
  games: RecentGame[],
  now: number,
): Pick<
  ProfileSummary,
  | "recentGames"
  | "matchCount"
  | "recentWinRate"
  | "recentWinRateSampleSize"
  | "avgKda"
  | "avgKills"
  | "avgDeaths"
  | "avgAssists"
  | "avgCsPerMin"
  | "avgDamage"
  | "avgGold"
  | "streak"
  | "score"
  | "preferredRole"
  | "roleBreakdown"
  | "trends"
  | "topChampions"
  | "championBreakdown"
> {
  const completed = games.filter((g) => g.result !== "remake");
  const sampleSize = completed.length;

  const trends: ProfileSummary["trends"] = {
    labels: [], winRate: [], kda: [], sampleSize: 0, averageWinRate: null, averageKda: null,
  };
  const today = new Date(now);
  today.setHours(0, 0, 0, 0);
  const weekStart = new Date(today);
  weekStart.setDate(weekStart.getDate() - 6);
  const weekMatches = completed.filter((game) => game.playedAtMs >= weekStart.getTime() && game.playedAtMs <= now);
  for (let offset = -6; offset <= 0; offset += 1) {
    const start = new Date(today);
    start.setDate(start.getDate() + offset);
    const end = new Date(start);
    end.setDate(end.getDate() + 1);
    const dayMatches = weekMatches.filter((game) => game.playedAtMs >= start.getTime() && game.playedAtMs < end.getTime());
    trends.labels.push(offset === 0 ? "今天" : new Intl.DateTimeFormat("zh-CN", { month: "numeric", day: "numeric" }).format(start));
    trends.winRate.push(winRate(dayMatches));
    trends.kda.push(averageKda(dayMatches));
  }
  trends.sampleSize = weekMatches.length;
  trends.averageWinRate = winRate(weekMatches);
  trends.averageKda = averageKda(weekMatches);

  let avgKills = 0;
  let avgDeaths = 0;
  let avgAssists = 0;
  let avgKda: number | null = null;
  let avgCsPerMin: number | null = null;
  let avgDamage: number | null = null;
  let avgGold: number | null = null;
  let streak = 0;
  let score: number | null = null;

  if (sampleSize > 0) {
    const totalK = completed.reduce((s, g) => s + g.kills, 0);
    const totalD = completed.reduce((s, g) => s + g.deaths, 0);
    const totalA = completed.reduce((s, g) => s + g.assists, 0);
    avgKills = Math.round((totalK / sampleSize) * 10) / 10;
    avgDeaths = Math.round((totalD / sampleSize) * 10) / 10;
    avgAssists = Math.round((totalA / sampleSize) * 10) / 10;
    const kdaRaw = (totalK + totalA) / Math.max(totalD, 1);
    avgKda = Math.round(kdaRaw * 10) / 10;
    avgCsPerMin = Math.round((completed.reduce((s, g) => s + g.csPerMin, 0) / sampleSize) * 10) / 10;
    const totalDmg = completed.reduce((s, g) => s + g.damage, 0);
    const totalGold = completed.reduce((s, g) => s + g.gold, 0);
    avgDamage = totalDmg > 0 ? Math.round(totalDmg / sampleSize) : null;
    avgGold = totalGold > 0 ? Math.round(totalGold / sampleSize) : null;

    const firstWin = completed[0].result === "win";
    let streakCount = 0;
    for (const m of completed) {
      if ((m.result === "win") === firstWin) streakCount += 1;
      else break;
    }
    streak = firstWin ? streakCount : -streakCount;

    const wins = completed.filter((g) => g.result === "win").length;
    const wrPart = (wins / sampleSize) * 52;
    const kdaPart = (Math.min(kdaRaw, 6) / 6) * 42;
    const streakPart = Math.max(-5, Math.min(5, streak)) * 1.2;
    score = Math.round(Math.max(20, Math.min(99, wrPart + kdaPart + streakPart)));
  }

  const championMatches = new Map<number, RecentGame[]>();
  for (const game of completed) {
    const key = game.championId ?? 0;
    const list = championMatches.get(key) ?? [];
    list.push(game);
    championMatches.set(key, list);
  }
  const championBreakdown: ProfileChampionStat[] = [...championMatches]
    .sort((first, second) => second[1].length - first[1].length || (winRate(second[1]) ?? 0) - (winRate(first[1]) ?? 0))
    .map(([id, list]) => {
      const n = list.length;
      const wins = list.filter((g) => g.result === "win").length;
      const tk = list.reduce((s, g) => s + g.kills, 0);
      const td = list.reduce((s, g) => s + g.deaths, 0);
      const ta = list.reduce((s, g) => s + g.assists, 0);
      return {
        championId: id || undefined,
        name: list[0].champion,
        role: mostPlayedRole(list)?.name ?? "",
        games: n,
        wins,
        winRate: winRate(list) ?? 0,
        avgKda: Math.round(((tk + ta) / Math.max(td, 1)) * 10) / 10,
        avgKills: Math.round((tk / n) * 10) / 10,
        avgDeaths: Math.round((td / n) * 10) / 10,
        avgAssists: Math.round((ta / n) * 10) / 10,
        avgDamage: Math.round(list.reduce((s, g) => s + g.damage, 0) / n),
        avgCsPerMin: Math.round((list.reduce((s, g) => s + g.csPerMin, 0) / n) * 10) / 10,
        avgGold: Math.round(list.reduce((s, g) => s + g.gold, 0) / n),
        color: COLORS[id % COLORS.length],
      };
    });

  return {
    recentGames: games,
    matchCount: games.length,
    recentWinRate: winRate(completed),
    recentWinRateSampleSize: sampleSize,
    avgKda,
    avgKills,
    avgDeaths,
    avgAssists,
    avgCsPerMin,
    avgDamage,
    avgGold,
    streak,
    score,
    preferredRole: mostPlayedRole(completed),
    roleBreakdown: computeRoleBreakdown(completed),
    trends,
    topChampions: championBreakdown.slice(0, 5),
    championBreakdown,
  };
}

export function summarizeProfile(raw: NativeProfile, favorites: number, now = Date.now()): ProfileSummary {
  const seen = new Set<string>();
  const matches = [...(raw.matches ?? [])]
    .sort((first, second) => second.playedAtMs - first.playedAtMs)
    .filter((game) => {
      if (seen.has(game.id)) return false;
      seen.add(game.id);
      return true;
    })
    .map((game) => toRecentGame(game, now));

  const computed = summarizeGames(matches, now);
  const ranks = raw.ranks && raw.ranks.length > 0 ? raw.ranks : (raw.rank ? [raw.rank] : []);

  return {
    summoner: { ...raw.summoner, avatarLabel: Array.from(raw.summoner.name).slice(0, 2).join(""), avatarUrl: null },
    rank: raw.rank,
    ranks,
    matchHistoryAvailable: raw.matches !== null,
    mastery: raw.mastery ?? [],
    assets: { ...raw.assets, favorites },
    ...computed,
    source: "client",
    updatedAtMs: raw.updatedAtMs,
    warnings: [...raw.warnings],
  };
}

export function mergeProfileMatches(
  existing: ProfileSummary,
  extraMatches: ProfileMatch[],
  now = Date.now(),
): ProfileSummary {
  const seen = new Set(existing.recentGames.map((g) => g.id));
  const merged: RecentGame[] = [...existing.recentGames];
  for (const raw of extraMatches) {
    if (seen.has(raw.id)) continue;
    seen.add(raw.id);
    merged.push(toRecentGame(raw, now));
  }
  merged.sort((a, b) => b.playedAtMs - a.playedAtMs);
  return {
    ...existing,
    ...summarizeGames(merged, now),
    updatedAtMs: now,
  };
}

export async function getProfileSummary(native: boolean, favorites: number): Promise<ProfileSummary> {
  if (!native) {
    const profile = structuredClone(demoProfile);
    profile.assets.favorites = favorites;
    profile.updatedAtMs = Date.now();
    return profile;
  }
  const raw = await invoke<NativeProfile>("get_profile");
  const profile = summarizeProfile(raw, favorites);
  if (raw.summoner.iconPath) {
    try {
      profile.summoner.avatarUrl = await invoke<string>("get_skin_image", { path: raw.summoner.iconPath });
    } catch {
      // A missing avatar does not hide the account's readable statistics.
    }
  }
  return profile;
}

export async function getMoreProfileMatches(begIndex: number, endIndex: number): Promise<ProfileMatch[]> {
  return invoke<ProfileMatch[]>("get_profile_matches", { begIndex, endIndex });
}

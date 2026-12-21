import type { AppPreferences, AugmentStat, AssistantLog, ChampionStat, MatchDetail, MatchTimeline, ProfileSummary, RecentGame } from "./types";

export const DEFAULT_PREFERENCES: AppPreferences = {
  themeMode: "system",
  accentColor: "paper",
  compactMode: false,
  animations: true,
  launchAtStartup: false,
  autoAccept: false,
  autoAcceptDelaySeconds: 0,
  autoSkin: false,
  autoPopupCompanion: true,
  companionAlwaysOnTop: true,
  notify: true,
};

const NOW = Date.now();
const HOUR = 3600_000;

function demoGame(
  idx: number,
  championId: number,
  champion: string,
  result: RecentGame["result"],
  mode: string,
  queueId: number,
  role: string | null,
  k: number,
  d: number,
  a: number,
  cs: number,
  gold: number,
  damage: number,
  durationSeconds: number,
  hoursAgo: number,
  items: number[],
  extra?: Partial<RecentGame>,
): RecentGame {
  const mins = Math.max(1, durationSeconds / 60);
  return {
    id: `g-${idx}`,
    gameId: 9000 + idx,
    championId,
    champion,
    championShort: Array.from(champion).slice(0, 2).join(""),
    result,
    mode,
    queueId,
    role,
    champLevel: Math.min(18, Math.max(11, Math.round(mins * 0.56))),
    kda: `${k} / ${d} / ${a}`,
    kills: k,
    deaths: d,
    assists: a,
    kdaRatio: Math.round(((k + a) / Math.max(d, 1)) * 10) / 10,
    cs,
    csPerMin: Math.round((cs / mins) * 10) / 10,
    gold,
    damage,
    damageTaken: Math.round(damage * 0.62),
    damageMitigated: Math.round(damage * 0.45),
    totalHeal: Math.round(damage * 0.18),
    turretDamage: Math.round(damage * 0.24),
    objectiveDamage: Math.round(damage * 0.42),
    physicalDamage: Math.round(damage * 0.72),
    magicDamage: Math.round(damage * 0.12),
    trueDamage: Math.round(damage * 0.16),
    visionScore: role ? Math.round(mins * 0.85) : 0,
    wardsPlaced: role ? Math.round(mins * 0.35) : 0,
    wardsKilled: role ? Math.round(mins * 0.15) : 0,
    controlWards: role ? 2 : 0,
    ccTime: 14 + (idx % 12),
    doubleKills: k >= 8 ? 1 : 0,
    tripleKills: k >= 12 ? 1 : 0,
    quadraKills: k >= 16 ? 1 : 0,
    pentaKills: 0,
    largestMultiKill: k >= 16 ? 4 : k >= 12 ? 3 : k >= 8 ? 2 : 1,
    largestKillingSpree: Math.max(2, Math.round(k * 0.6)),
    firstBlood: idx % 5 === 1,
    items,
    trinket: 3363,
    spell1Id: 4,
    spell2Id: role === "打野" ? 11 : role === "中路" ? 14 : 7,
    perkPrimaryId: 8008,
    perkSubStyle: 8200,
    augments: queueId === 2400 ? [1, 2, 3, 4] : [],
    duration: `${Math.floor(durationSeconds / 60)}:${String(durationSeconds % 60).padStart(2, "0")}`,
    durationSeconds,
    playedAt: hoursAgo < 1 ? `${Math.round(hoursAgo * 60)} 分钟前` : hoursAgo < 24 ? `${Math.round(hoursAgo)} 小时前` : `${Math.floor(hoursAgo / 24)} 天前`,
    playedAtMs: NOW - Math.round(hoursAgo * HOUR),
    ...extra,
  };
}

const DEMO_GAMES: RecentGame[] = [
  demoGame(1, 67, "薇恩", "win", "单双排位", 420, "下路", 11, 2, 7, 224, 15200, 34800, 1694, 0.2, [3153, 3124, 3006, 3091, 3026, 3046]),
  demoGame(2, 145, "卡莎", "win", "单双排位", 420, "下路", 13, 4, 6, 208, 16100, 38400, 1902, 2, [3124, 3087, 3006, 3115, 3157]),
  demoGame(3, 67, "薇恩", "win", "单双排位", 420, "下路", 9, 3, 8, 196, 13800, 29100, 1620, 5, [3153, 3124, 3006, 3091, 3046]),
  demoGame(4, 498, "霞", "loss", "单双排位", 420, "下路", 4, 7, 9, 174, 11200, 21400, 1568, 18, [3095, 3006, 3031, 3036]),
  demoGame(5, 21, "厄运小姐", "win", "极地大乱斗", 450, null, 18, 6, 22, 92, 16800, 46200, 1176, 22, [3142, 6676, 3036, 3031, 3006, 3814]),
  demoGame(6, 236, "卢锡安", "win", "单双排位", 420, "下路", 8, 3, 11, 201, 14300, 28900, 1791, 28, [3508, 3006, 3031, 3094, 3036]),
  demoGame(7, 103, "阿狸", "win", "海克斯大乱斗", 2400, null, 14, 5, 19, 78, 15900, 41200, 1084, 32, [6655, 3020, 4645, 3089, 3157]),
  demoGame(8, 67, "薇恩", "loss", "灵活排位", 440, "下路", 6, 6, 5, 212, 13100, 26700, 1840, 44, [3153, 3124, 3006, 3091]),
  demoGame(9, 145, "卡莎", "win", "单双排位", 420, "下路", 10, 2, 9, 231, 15600, 33900, 1730, 50, [3087, 3124, 3006, 3115, 3157]),
  demoGame(10, 22, "艾希", "win", "极地大乱斗", 450, null, 9, 5, 27, 84, 14100, 31800, 1140, 55, [3153, 3085, 3006, 3033, 3091]),
  demoGame(11, 81, "伊泽瑞尔", "loss", "单双排位", 420, "下路", 5, 5, 7, 189, 12200, 27600, 1660, 70, [3078, 3042, 3158, 3036]),
  demoGame(12, 67, "薇恩", "win", "单双排位", 420, "下路", 12, 3, 6, 228, 15900, 37200, 1785, 76, [3153, 3124, 3006, 3046, 3026]),
  demoGame(13, 145, "卡莎", "win", "单双排位", 420, "下路", 8, 4, 10, 198, 13900, 28500, 1690, 92, [3087, 3124, 3006, 3115]),
  demoGame(14, 117, "璐璐", "win", "灵活排位", 440, "辅助", 1, 2, 23, 28, 9800, 9600, 1610, 100, [3869, 3158, 3504, 3107, 3222]),
  demoGame(15, 236, "卢锡安", "loss", "单双排位", 420, "下路", 7, 6, 4, 184, 12400, 24900, 1590, 118, [3508, 3006, 3031, 3094]),
  demoGame(16, 498, "霞", "win", "单双排位", 420, "下路", 9, 2, 11, 219, 14900, 31400, 1740, 124, [3095, 3006, 3031, 3046, 3036]),
  demoGame(17, 67, "薇恩", "win", "海克斯大乱斗", 2400, null, 16, 7, 14, 88, 17200, 44600, 1190, 140, [3153, 3124, 3006, 3091, 3026]),
  demoGame(18, 81, "伊泽瑞尔", "win", "匹配模式", 430, "下路", 11, 3, 9, 206, 14700, 35100, 1710, 150, [3078, 3042, 3158, 3156, 3036]),
  demoGame(19, 145, "卡莎", "loss", "单双排位", 420, "下路", 5, 6, 8, 192, 12700, 25300, 1680, 168, [3087, 3124, 3006, 3115]),
  demoGame(20, 67, "薇恩", "win", "单双排位", 420, "下路", 10, 2, 8, 218, 15100, 33600, 1720, 180, [3153, 3124, 3006, 3091, 3046]),
];

export const demoProfile: ProfileSummary = {
  summoner: { puuid: "demo-self", name: "薇恩玩家", tag: "CN1", region: "峡谷之巅", level: 186, avatarLabel: "VN", avatarUrl: null },
  rank: { queue: "单双排", tier: "钻石", division: "III", ranked: true, points: 74, winRate: 58, wins: 42, losses: 30 },
  ranks: [
    { queue: "单双排", tier: "钻石", division: "III", ranked: true, points: 74, winRate: 58, wins: 42, losses: 30 },
    { queue: "灵活排位", tier: "翡翠", division: "I", ranked: true, points: 48, winRate: 62, wins: 26, losses: 16 },
  ],
  recentGames: DEMO_GAMES,
  matchHistoryAvailable: true,
  matchCount: 20,
  recentWinRate: 75,
  recentWinRateSampleSize: 20,
  avgKda: 5.0,
  avgKills: 9.5,
  avgDeaths: 4.1,
  avgAssists: 10.8,
  avgCsPerMin: 6.9,
  avgDamage: 31540,
  avgGold: 14195,
  streak: 3,
  score: 86,
  preferredRole: { name: "下路", share: 93, sampleSize: 15 },
  roleBreakdown: [
    { name: "下路", games: 14, share: 93, winRate: 71 },
    { name: "辅助", games: 1, share: 7, winRate: 100 },
  ],
  mastery: [
    { championId: 67, championName: "薇恩", level: 24, points: 342800 },
    { championId: 145, championName: "卡莎", level: 18, points: 218400 },
    { championId: 498, championName: "霞", level: 14, points: 146200 },
    { championId: 236, championName: "卢锡安", level: 11, points: 98500 },
    { championId: 81, championName: "伊泽瑞尔", level: 9, points: 74100 },
  ],
  assets: { championsOwned: 92, championsTotal: 171, skinsOwned: 146, skinsTotal: 812, favorites: 18 },
  trends: { labels: ["周一", "周二", "周三", "周四", "周五", "周六", "今天"], winRate: [50, 67, 50, 75, 67, 80, 100], kda: [3.2, 4.1, 3.0, 4.8, 4.4, 5.2, 6.8], sampleSize: 14, averageWinRate: 71, averageKda: 4.7 },
  topChampions: [
    { championId: 67, name: "薇恩", role: "下路", games: 6, wins: 5, winRate: 83, avgKda: 5.1, avgKills: 10.7, avgDeaths: 3.8, avgAssists: 8.0, avgDamage: 34333, avgCsPerMin: 7.4, avgGold: 15050, color: "#7bcfb0" },
    { championId: 145, name: "卡莎", role: "下路", games: 4, wins: 3, winRate: 75, avgKda: 4.3, avgKills: 9.0, avgDeaths: 4.0, avgAssists: 8.3, avgDamage: 31525, avgCsPerMin: 7.1, avgGold: 14575, color: "#8f9ee9" },
    { championId: 498, name: "霞", role: "下路", games: 2, wins: 1, winRate: 50, avgKda: 3.7, avgKills: 6.5, avgDeaths: 4.5, avgAssists: 10.0, avgDamage: 26400, avgCsPerMin: 7.1, avgGold: 13050, color: "#d99bca" },
    { championId: 236, name: "卢锡安", role: "下路", games: 2, wins: 1, winRate: 50, avgKda: 3.3, avgKills: 7.5, avgDeaths: 4.5, avgAssists: 7.5, avgDamage: 26900, avgCsPerMin: 6.8, avgGold: 13350, color: "#e0b476" },
    { championId: 81, name: "伊泽瑞尔", role: "下路", games: 2, wins: 1, winRate: 50, avgKda: 4.0, avgKills: 8.0, avgDeaths: 4.0, avgAssists: 8.0, avgDamage: 31350, avgCsPerMin: 7.0, avgGold: 13450, color: "#8eb7d9" },
  ],
  championBreakdown: [
    { championId: 67, name: "薇恩", role: "下路", games: 6, wins: 5, winRate: 83, avgKda: 5.1, avgKills: 10.7, avgDeaths: 3.8, avgAssists: 8.0, avgDamage: 34333, avgCsPerMin: 7.4, avgGold: 15050, color: "#7bcfb0" },
    { championId: 145, name: "卡莎", role: "下路", games: 4, wins: 3, winRate: 75, avgKda: 4.3, avgKills: 9.0, avgDeaths: 4.0, avgAssists: 8.3, avgDamage: 31525, avgCsPerMin: 7.1, avgGold: 14575, color: "#8f9ee9" },
    { championId: 498, name: "霞", role: "下路", games: 2, wins: 1, winRate: 50, avgKda: 3.7, avgKills: 6.5, avgDeaths: 4.5, avgAssists: 10.0, avgDamage: 26400, avgCsPerMin: 7.1, avgGold: 13050, color: "#d99bca" },
    { championId: 236, name: "卢锡安", role: "下路", games: 2, wins: 1, winRate: 50, avgKda: 3.3, avgKills: 7.5, avgDeaths: 4.5, avgAssists: 7.5, avgDamage: 26900, avgCsPerMin: 6.8, avgGold: 13350, color: "#e0b476" },
    { championId: 81, name: "伊泽瑞尔", role: "下路", games: 2, wins: 1, winRate: 50, avgKda: 4.0, avgKills: 8.0, avgDeaths: 4.0, avgAssists: 8.0, avgDamage: 31350, avgCsPerMin: 7.0, avgGold: 13450, color: "#8eb7d9" },
    { championId: 21, name: "厄运小姐", role: "", games: 1, wins: 1, winRate: 100, avgKda: 6.7, avgKills: 18, avgDeaths: 6, avgAssists: 22, avgDamage: 46200, avgCsPerMin: 4.7, avgGold: 16800, color: "#7bcfb0" },
    { championId: 103, name: "阿狸", role: "", games: 1, wins: 1, winRate: 100, avgKda: 6.6, avgKills: 14, avgDeaths: 5, avgAssists: 19, avgDamage: 41200, avgCsPerMin: 4.3, avgGold: 15900, color: "#8f9ee9" },
    { championId: 22, name: "艾希", role: "", games: 1, wins: 1, winRate: 100, avgKda: 7.2, avgKills: 9, avgDeaths: 5, avgAssists: 27, avgDamage: 31800, avgCsPerMin: 4.4, avgGold: 14100, color: "#d99bca" },
    { championId: 117, name: "璐璐", role: "辅助", games: 1, wins: 1, winRate: 100, avgKda: 12.0, avgKills: 1, avgDeaths: 2, avgAssists: 23, avgDamage: 9600, avgCsPerMin: 1.0, avgGold: 9800, color: "#e0b476" },
  ],
  source: "demo",
  updatedAtMs: 0,
  warnings: [],
};

export function buildDemoMatchDetail(gameId: number): MatchDetail {
  return {
    gameId,
    mode: "单双排位",
    queueId: 420,
    mapId: 11,
    gameVersion: "14.23",
    endedInSurrender: false,
    endedInEarlySurrender: false,
    durationSeconds: 1694,
    playedAtMs: Date.now() - 1800_000,
    teams: [
      {
        teamId: 100, win: true, kills: 29, deaths: 15, assists: 56, totalDamage: 126400, totalGold: 64200,
        towerKills: 9, inhibitorKills: 2, dragonKills: 3, baronKills: 1, riftHeraldKills: 1, hordeKills: 4,
        firstBlood: true, firstTower: true, firstDragon: true, firstBaron: true, firstInhibitor: true,
        bans: [157, 238, 122, 555, 777],
        players: [
          { puuid: "demo-top-1", gameName: "青衫落拓", tagLine: "1024", teamId: 100, championId: 516, championName: "奥恩", champLevel: 16, kills: 4, deaths: 3, assists: 13, cs: 196, gold: 11800, goldSpent: 11200, damage: 21400, physicalDamage: 7200, magicDamage: 13400, trueDamage: 800, damageTaken: 34200, damageMitigated: 41800, totalHeal: 4200, turretDamage: 3200, objectiveDamage: 7400, visionScore: 24, wardsPlaced: 10, wardsKilled: 4, controlWards: 2, ccTime: 38, doubleKills: 0, tripleKills: 0, quadraKills: 0, pentaKills: 0, largestMultiKill: 1, largestKillingSpree: 2, largestCrit: 0, firstBlood: false, win: true, items: [3068, 3047, 3075, 3110, 3083], trinket: 3340, spell1Id: 4, spell2Id: 12, perkPrimaryId: 8437, perkSubStyle: 8300, augments: [], role: "上路", isSelf: false, killParticipation: 59, damageShare: 17, score: 78, mvp: false, svp: false },
          { puuid: "demo-jg-1", gameName: "听风起", tagLine: "3301", teamId: 100, championId: 64, championName: "李青", champLevel: 15, kills: 6, deaths: 4, assists: 12, cs: 168, gold: 12600, goldSpent: 11900, damage: 22800, physicalDamage: 18600, magicDamage: 2400, trueDamage: 1800, damageTaken: 26800, damageMitigated: 21400, totalHeal: 8900, turretDamage: 2400, objectiveDamage: 26400, visionScore: 31, wardsPlaced: 14, wardsKilled: 6, controlWards: 4, ccTime: 22, doubleKills: 1, tripleKills: 0, quadraKills: 0, pentaKills: 0, largestMultiKill: 2, largestKillingSpree: 3, largestCrit: 0, firstBlood: false, win: true, items: [6692, 3111, 3071, 6333, 3053], trinket: 3340, spell1Id: 4, spell2Id: 11, perkPrimaryId: 8010, perkSubStyle: 8300, augments: [], role: "打野", isSelf: false, killParticipation: 62, damageShare: 18, score: 80, mvp: false, svp: false },
          { puuid: "demo-mid-1", gameName: "江上清风", tagLine: "4096", teamId: 100, championId: 103, championName: "阿狸", champLevel: 16, kills: 7, deaths: 3, assists: 10, cs: 214, gold: 13800, goldSpent: 13100, damage: 31800, physicalDamage: 2200, magicDamage: 23400, trueDamage: 6200, damageTaken: 16400, damageMitigated: 9800, totalHeal: 5600, turretDamage: 4100, objectiveDamage: 8900, visionScore: 26, wardsPlaced: 11, wardsKilled: 5, controlWards: 3, ccTime: 24, doubleKills: 1, tripleKills: 0, quadraKills: 0, pentaKills: 0, largestMultiKill: 2, largestKillingSpree: 4, largestCrit: 0, firstBlood: false, win: true, items: [6655, 3020, 4645, 3157, 3089], trinket: 3364, spell1Id: 4, spell2Id: 14, perkPrimaryId: 8112, perkSubStyle: 8200, augments: [], role: "中路", isSelf: false, killParticipation: 59, damageShare: 25, score: 84, mvp: false, svp: false },
          { puuid: "demo-self", gameName: "薇恩玩家", tagLine: "CN1", teamId: 100, championId: 67, championName: "薇恩", champLevel: 16, kills: 11, deaths: 2, assists: 7, cs: 224, gold: 15200, goldSpent: 14600, damage: 38600, physicalDamage: 24800, magicDamage: 2600, trueDamage: 11200, damageTaken: 14200, damageMitigated: 9400, totalHeal: 4800, turretDamage: 7400, objectiveDamage: 18200, visionScore: 22, wardsPlaced: 9, wardsKilled: 4, controlWards: 2, ccTime: 14, doubleKills: 2, tripleKills: 1, quadraKills: 0, pentaKills: 0, largestMultiKill: 3, largestKillingSpree: 6, largestCrit: 842, firstBlood: true, win: true, items: [3153, 3124, 3006, 3091, 3046, 3026], trinket: 3363, spell1Id: 4, spell2Id: 7, perkPrimaryId: 8008, perkSubStyle: 8200, augments: [], role: "下路", isSelf: true, killParticipation: 62, damageShare: 31, score: 93, mvp: true, svp: false },
          { puuid: "demo-sup-1", gameName: "轻舟过万山", tagLine: "2048", teamId: 100, championId: 117, championName: "璐璐", champLevel: 14, kills: 1, deaths: 3, assists: 14, cs: 34, gold: 10800, goldSpent: 9900, damage: 11800, physicalDamage: 1400, magicDamage: 9800, trueDamage: 600, damageTaken: 11200, damageMitigated: 14200, totalHeal: 6400, turretDamage: 1200, objectiveDamage: 2900, visionScore: 54, wardsPlaced: 28, wardsKilled: 11, controlWards: 7, ccTime: 29, doubleKills: 0, tripleKills: 0, quadraKills: 0, pentaKills: 0, largestMultiKill: 1, largestKillingSpree: 1, largestCrit: 0, firstBlood: false, win: true, items: [3869, 3158, 3504, 3107, 3222], trinket: 3364, spell1Id: 4, spell2Id: 3, perkPrimaryId: 8214, perkSubStyle: 8400, augments: [], role: "辅助", isSelf: false, killParticipation: 52, damageShare: 9, score: 79, mvp: false, svp: false },
        ],
      },
      {
        teamId: 200, win: false, kills: 15, deaths: 29, assists: 26, totalDamage: 96800, totalGold: 53400,
        towerKills: 3, inhibitorKills: 0, dragonKills: 1, baronKills: 0, riftHeraldKills: 0, hordeKills: 2,
        firstBlood: false, firstTower: false, firstDragon: false, firstBaron: false, firstInhibitor: false,
        bans: [145, 222, 498, 236, 412],
        players: [
          { puuid: "demo-e-top", gameName: "北风卷地", tagLine: "7788", teamId: 200, championId: 24, championName: "贾克斯", champLevel: 15, kills: 4, deaths: 6, assists: 3, cs: 202, gold: 11600, goldSpent: 11100, damage: 21200, physicalDamage: 14400, magicDamage: 5600, trueDamage: 1200, damageTaken: 29400, damageMitigated: 25600, totalHeal: 3800, turretDamage: 5200, objectiveDamage: 9100, visionScore: 18, wardsPlaced: 8, wardsKilled: 3, controlWards: 1, ccTime: 16, doubleKills: 0, tripleKills: 0, quadraKills: 0, pentaKills: 0, largestMultiKill: 1, largestKillingSpree: 2, largestCrit: 0, firstBlood: false, win: false, items: [3078, 3047, 3161, 3157], trinket: 3340, spell1Id: 4, spell2Id: 12, perkPrimaryId: 8008, perkSubStyle: 8300, augments: [], role: "上路", isSelf: false, killParticipation: 47, damageShare: 22, score: 61, mvp: false, svp: false },
          { puuid: "demo-e-jg", gameName: "孤影残月", tagLine: "6612", teamId: 200, championId: 254, championName: "蔚", champLevel: 14, kills: 2, deaths: 6, assists: 7, cs: 148, gold: 10100, goldSpent: 9800, damage: 15400, physicalDamage: 13800, magicDamage: 800, trueDamage: 800, damageTaken: 28100, damageMitigated: 24200, totalHeal: 5200, turretDamage: 1100, objectiveDamage: 14800, visionScore: 24, wardsPlaced: 9, wardsKilled: 6, controlWards: 3, ccTime: 31, doubleKills: 0, tripleKills: 0, quadraKills: 0, pentaKills: 0, largestMultiKill: 1, largestKillingSpree: 1, largestCrit: 0, firstBlood: false, win: false, items: [6610, 3111, 3071, 3053], trinket: 3364, spell1Id: 4, spell2Id: 11, perkPrimaryId: 8010, perkSubStyle: 8300, augments: [], role: "打野", isSelf: false, killParticipation: 60, damageShare: 16, score: 58, mvp: false, svp: false },
          { puuid: "demo-e-mid", gameName: "晚风知我意", tagLine: "8848", teamId: 200, championId: 61, championName: "奥莉安娜", champLevel: 15, kills: 5, deaths: 5, assists: 6, cs: 218, gold: 12400, goldSpent: 12000, damage: 28900, physicalDamage: 1800, magicDamage: 26300, trueDamage: 800, damageTaken: 17900, damageMitigated: 11200, totalHeal: 2100, turretDamage: 2600, objectiveDamage: 6200, visionScore: 22, wardsPlaced: 10, wardsKilled: 3, controlWards: 2, ccTime: 26, doubleKills: 1, tripleKills: 0, quadraKills: 0, pentaKills: 0, largestMultiKill: 2, largestKillingSpree: 3, largestCrit: 0, firstBlood: false, win: false, items: [3003, 3020, 4645, 3157], trinket: 3363, spell1Id: 4, spell2Id: 12, perkPrimaryId: 8230, perkSubStyle: 8300, augments: [], role: "中路", isSelf: false, killParticipation: 73, damageShare: 30, score: 74, mvp: false, svp: true },
          { puuid: "demo-e-adc", gameName: "星河入梦", tagLine: "9901", teamId: 200, championId: 81, championName: "伊泽瑞尔", champLevel: 14, kills: 3, deaths: 6, assists: 4, cs: 194, gold: 11200, goldSpent: 10600, damage: 22900, physicalDamage: 16800, magicDamage: 5400, trueDamage: 700, damageTaken: 16200, damageMitigated: 8100, totalHeal: 1900, turretDamage: 2100, objectiveDamage: 5800, visionScore: 17, wardsPlaced: 8, wardsKilled: 2, controlWards: 1, ccTime: 4, doubleKills: 0, tripleKills: 0, quadraKills: 0, pentaKills: 0, largestMultiKill: 1, largestKillingSpree: 2, largestCrit: 0, firstBlood: false, win: false, items: [3078, 3042, 3158, 3036], trinket: 3363, spell1Id: 4, spell2Id: 7, perkPrimaryId: 8005, perkSubStyle: 8300, augments: [], role: "下路", isSelf: false, killParticipation: 47, damageShare: 24, score: 56, mvp: false, svp: false },
          { puuid: "demo-e-sup", gameName: "长安旧雪", tagLine: "5510", teamId: 200, championId: 89, championName: "蕾欧娜", champLevel: 12, kills: 1, deaths: 6, assists: 6, cs: 29, gold: 8100, goldSpent: 7600, damage: 8400, physicalDamage: 2100, magicDamage: 5900, trueDamage: 400, damageTaken: 25400, damageMitigated: 31200, totalHeal: 1800, turretDamage: 400, objectiveDamage: 1500, visionScore: 44, wardsPlaced: 24, wardsKilled: 8, controlWards: 5, ccTime: 48, doubleKills: 0, tripleKills: 0, quadraKills: 0, pentaKills: 0, largestMultiKill: 1, largestKillingSpree: 1, largestCrit: 0, firstBlood: false, win: false, items: [3877, 3047, 3190, 3109], trinket: 3364, spell1Id: 4, spell2Id: 14, perkPrimaryId: 8439, perkSubStyle: 8300, augments: [], role: "辅助", isSelf: false, killParticipation: 47, damageShare: 9, score: 53, mvp: false, svp: false },
        ],
      },
    ],
  };
}

export function buildDemoMatchTimeline(gameId: number): MatchTimeline {
  const diffs = [0, 120, -240, 480, 920, 640, 1450, 2100, 1780, 2640, 3200, 2900, 4100, 5200, 4800, 6100, 7400, 8200, 9100, 10800];
  const frames = diffs.map((diff, i) => {
    const base = 2500 + i * 2650;
    const blueGold = Math.max(2500, base + Math.round(diff / 2));
    const redGold = Math.max(2500, base - Math.round(diff / 2));
    return {
      minute: Math.round(i * 1.5),
      blueGold,
      redGold,
      goldDiff: diff,
      blueKills: Math.round((i / diffs.length) * 29),
      redKills: Math.round((i / diffs.length) * 15),
    };
  });
  return {
    gameId,
    frames,
    peakBlueLead: 10800,
    peakRedLead: -240,
    events: [
      { timestampMs: 194000, minute: 3, kind: "first-blood", teamId: 100, title: "一血爆发", detail: "蓝色方拿下一血" },
      { timestampMs: 392000, minute: 6, kind: "monster", teamId: 100, title: "虚空巢虫", detail: "蓝色方击杀虚空巢虫" },
      { timestampMs: 510000, minute: 8, kind: "monster", teamId: 100, title: "海洋亚龙", detail: "蓝色方击杀海洋亚龙" },
      { timestampMs: 840000, minute: 14, kind: "monster", teamId: 100, title: "峡谷先锋", detail: "蓝色方击杀峡谷先锋" },
      { timestampMs: 912000, minute: 15, kind: "tower", teamId: 100, title: "摧毁下路防御塔", detail: "蓝色方推掉红方下路防御塔" },
      { timestampMs: 1120000, minute: 18, kind: "monster", teamId: 200, title: "炼狱亚龙", detail: "红色方击杀炼狱亚龙" },
      { timestampMs: 1380000, minute: 23, kind: "monster", teamId: 100, title: "纳什男爵", detail: "蓝色方击杀纳什男爵" },
      { timestampMs: 1510000, minute: 25, kind: "inhibitor", teamId: 100, title: "摧毁中路水晶", detail: "蓝色方推掉红方中路水晶" },
    ],
  };
}

export const demoChampions: ChampionStat[] = [
  { id: 1, name: "厄塔汗", shortName: "ET", role: "上路", tier: "S+", winRate: 54.8, pickRate: 7.2, banRate: 18.1, kda: 3.4, trend: "up", color: "#d6a36f", source: "demo" },
  { id: 2, name: "卡莎", shortName: "KA", role: "下路", tier: "S", winRate: 53.9, pickRate: 12.4, banRate: 9.8, kda: 3.7, trend: "up", color: "#8f9ee9", source: "demo" },
  { id: 3, name: "翠神", shortName: "IV", role: "打野", tier: "S", winRate: 53.5, pickRate: 4.1, banRate: 6.3, kda: 3.9, trend: "flat", color: "#79c9a0", source: "demo" },
  { id: 4, name: "丽桑卓", shortName: "LI", role: "中路", tier: "A+", winRate: 52.8, pickRate: 6.8, banRate: 7.4, kda: 3.1, trend: "up", color: "#9cabe9", source: "demo" },
  { id: 5, name: "蕾欧娜", shortName: "LE", role: "辅助", tier: "A+", winRate: 52.4, pickRate: 9.5, banRate: 8.9, kda: 2.8, trend: "down", color: "#e0b476", source: "demo" },
  { id: 6, name: "薇恩", shortName: "VN", role: "下路", tier: "A", winRate: 51.9, pickRate: 5.8, banRate: 4.2, kda: 3.2, trend: "flat", color: "#7bcfb0", source: "demo" },
  { id: 7, name: "奥恩", shortName: "OR", role: "上路", tier: "A", winRate: 51.4, pickRate: 5.4, banRate: 5.1, kda: 2.9, trend: "down", color: "#b78d72", source: "demo" },
];

export const demoAugments: AugmentStat[] = [
  { id: "a-1", name: "终极刷新", description: "终极技能急速与额外伤害提升。", winRate: 61.8, pickRate: 12.6, sampleSize: 18420, tier: "S", color: "#d8af70", source: "demo" },
  { id: "a-2", name: "珠光护手", description: "技能暴击并强化法术伤害。", winRate: 60.4, pickRate: 8.9, sampleSize: 12940, tier: "S", color: "#d58aba", source: "demo" },
  { id: "a-3", name: "魔法飞弹", description: "技能命中后发射追踪魔法飞弹。", winRate: 59.7, pickRate: 14.1, sampleSize: 20580, tier: "A+", color: "#8aa4e5", source: "demo" },
  { id: "a-4", name: "不倒翁", description: "生命值较低时获得护盾和韧性。", winRate: 57.9, pickRate: 10.4, sampleSize: 15110, tier: "A", color: "#7fc6a5", source: "demo" },
  { id: "a-5", name: "雪球大作战", description: "雪球命中后获得额外突进与伤害。", winRate: 56.8, pickRate: 18.7, sampleSize: 27100, tier: "A", color: "#8eb7d9", source: "demo" },
];

export const demoAssistantLogs: AssistantLog[] = [
  { id: "l-1", time: "14:32:08", action: "换肤完成", detail: "薇恩 · 觅心猎手", status: "success" },
  { id: "l-2", time: "14:31:54", action: "检测到选人", detail: "召唤师峡谷 · 薇恩", status: "success" },
  { id: "l-3", time: "14:28:41", action: "自动接受对局", detail: "已确认进入房间", status: "success" },
];

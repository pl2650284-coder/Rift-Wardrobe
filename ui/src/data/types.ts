export type ProfileModeFilter = "all" | "ranked" | "aram" | "hextech" | "other";

export type ProfileRank = {
  queue: string;
  tier: string;
  division: string;
  ranked: boolean;
  points: number;
  winRate: number | null;
  wins: number;
  losses: number;
};

export type RecentGame = {
  id: string;
  gameId?: number;
  championId?: number;
  champion: string;
  championShort: string;
  result: "win" | "loss" | "remake";
  mode: string;
  queueId?: number;
  role?: string | null;
  champLevel?: number;
  kda: string;
  kills: number;
  deaths: number;
  assists: number;
  kdaRatio: number;
  cs: number;
  csPerMin: number;
  gold: number;
  damage: number;
  damageTaken: number;
  damageMitigated: number;
  totalHeal: number;
  turretDamage: number;
  objectiveDamage: number;
  physicalDamage: number;
  magicDamage: number;
  trueDamage: number;
  visionScore: number;
  wardsPlaced: number;
  wardsKilled: number;
  controlWards: number;
  ccTime: number;
  doubleKills: number;
  tripleKills: number;
  quadraKills: number;
  pentaKills: number;
  largestMultiKill: number;
  largestKillingSpree: number;
  firstBlood: boolean;
  items: number[];
  trinket: number;
  spell1Id: number;
  spell2Id: number;
  perkPrimaryId: number;
  perkSubStyle: number;
  augments: number[];
  duration: string;
  durationSeconds: number;
  playedAt: string;
  playedAtMs: number;
};

export type ProfileChampionStat = {
  championId?: number;
  name: string;
  role: string;
  games: number;
  wins: number;
  winRate: number;
  avgKda: number;
  avgKills: number;
  avgDeaths: number;
  avgAssists: number;
  avgDamage: number;
  avgCsPerMin: number;
  avgGold: number;
  color: string;
};

export type ProfileRoleStat = {
  name: string;
  games: number;
  share: number;
  winRate: number;
};

export type ProfileSummary = {
  summoner: {
    puuid?: string;
    name: string;
    tag: string;
    region: string;
    level: number;
    avatarLabel: string;
    avatarUrl: string | null;
  };
  rank: ProfileRank | null;
  ranks: ProfileRank[];
  recentGames: RecentGame[];
  matchHistoryAvailable: boolean;
  matchCount: number;
  recentWinRate: number | null;
  recentWinRateSampleSize: number;
  avgKda: number | null;
  avgKills: number;
  avgDeaths: number;
  avgAssists: number;
  avgCsPerMin: number | null;
  avgDamage: number | null;
  avgGold: number | null;
  streak: number;
  score: number | null;
  preferredRole: { name: string; share: number; sampleSize: number } | null;
  roleBreakdown: ProfileRoleStat[];
  mastery: ChampionMasteryItem[];
  assets: {
    championsOwned: number | null;
    championsTotal: number | null;
    skinsOwned: number | null;
    skinsTotal: number | null;
    favorites: number;
  };
  trends: {
    labels: string[];
    winRate: Array<number | null>;
    kda: Array<number | null>;
    sampleSize: number;
    averageWinRate: number | null;
    averageKda: number | null;
  };
  topChampions: ProfileChampionStat[];
  championBreakdown: ProfileChampionStat[];
  source: "client" | "demo";
  updatedAtMs: number;
  warnings: string[];
};

export type AssistantLog = {
  id: string;
  time: string;
  action: string;
  detail: string;
  status: "success" | "pending" | "error";
};

export type AutomationSnapshot = {
  autoAccept: boolean;
  autoAcceptDelaySeconds: number;
  configured: boolean;
  revision: number;
  logs: Array<Omit<AssistantLog, "time"> & { timestampMs: number }>;
};

export type ChampionStat = {
  id: number;
  iconPath?: string;
  iconUrl?: string;
  name: string;
  shortName: string;
  role: string;
  tier: string;
  winRate: number | null;
  pickRate: number | null;
  banRate: number | null;
  kda: number | null;
  trend: "up" | "down" | "flat";
  color: string;
  source: "official" | "third-party" | "demo" | "unavailable";
};

export type AugmentStat = {
  id: string;
  iconPath?: string;
  iconUrl?: string;
  name: string;
  description: string;
  winRate: number | null;
  pickRate: number | null;
  sampleSize: number | null;
  tier: string;
  color: string;
  source: "official" | "third-party" | "demo" | "unavailable";
};

export type AugmentCombo = {
  championId: number;
  augmentIds: string[];
  types: string[];
  url: string | null;
};

export type NewsDataMeta = {
  patch: string | null;
  updatedAtMs: number;
  officialSource: string;
  statsSource: string | null;
  warnings: string[];
  source: "official" | "third-party" | "demo" | "unavailable";
};

export type NewsData = {
  champions: ChampionStat[];
  augments: AugmentStat[];
  combos: AugmentCombo[];
  meta: NewsDataMeta;
};

export type AppPreferences = {
  themeMode: "system" | "dark" | "light";
  accentColor: string;
  compactMode: boolean;
  animations: boolean;
  launchAtStartup: boolean;
  autoAccept: boolean;
  autoAcceptDelaySeconds: number;
  autoSkin: boolean;
  autoPopupCompanion: boolean;
  companionAlwaysOnTop: boolean;
  notify: boolean;
};

export type RuntimeStatus = {
  wsConnected: boolean;
  connectionEpoch: number;
  sessionEpoch: number;
};

export type SavedPlayer = {
  puuid: string;
  selfPuuid: string;
  tag: string;
  note: string;
  updatedAtMs: number;
};

export type EncounteredGame = {
  gameId: number;
  puuid: string;
  selfPuuid: string;
  queueId: number;
  championId: number;
  sameTeam: boolean;
  result: string;
  playedAtMs: number;
};

export type SummonerOverview = {
  puuid: string;
  summonerId: number;
  gameName: string;
  tagLine: string;
  level: number;
  iconPath: string | null;
  privacy: string;
};

export type RankedEntry = {
  queueType: string;
  queueLabel: string;
  tier: string;
  division: string;
  ranked: boolean;
  points: number;
  wins: number;
  losses: number;
  winRate: number | null;
};

export type ChampionMasteryItem = {
  championId: number;
  championName: string;
  level: number;
  points: number;
};

export type PlayerMatchSummary = {
  id: string;
  gameId: number;
  championId: number;
  champion: string;
  result: "win" | "loss" | "remake";
  mode: string;
  queueId: number;
  role?: string | null;
  champLevel?: number;
  kills: number;
  deaths: number;
  assists: number;
  cs: number;
  gold: number;
  damage: number;
  durationSeconds: number;
  playedAtMs: number;
  items: number[];
  trinket?: number;
  spell1Id?: number;
  spell2Id?: number;
  largestMultiKill?: number;
  firstBlood?: boolean;
  augments?: number[];
};

export type PlayerRecentStats = {
  sampleSize: number;
  wins: number;
  losses: number;
  winRate: number | null;
  avgKda: number | null;
  avgKills: number;
  avgDeaths: number;
  avgAssists: number;
  streak: number;
  score: number | null;
};

export type PlayerDetail = {
  selfPuuid: string;
  summoner: SummonerOverview;
  ranks: RankedEntry[];
  matches: PlayerMatchSummary[];
  mastery: ChampionMasteryItem[];
  stats: PlayerRecentStats;
  saved: SavedPlayer | null;
  encountered: EncounteredGame[];
  warnings: string[];
};

export type MatchParticipant = {
  puuid: string;
  gameName: string;
  tagLine: string;
  teamId: number;
  championId: number;
  championName: string;
  champLevel?: number;
  kills: number;
  deaths: number;
  assists: number;
  cs: number;
  gold: number;
  goldSpent?: number;
  damage: number;
  physicalDamage?: number;
  magicDamage?: number;
  trueDamage?: number;
  damageTaken: number;
  damageMitigated?: number;
  totalHeal?: number;
  turretDamage?: number;
  objectiveDamage?: number;
  visionScore: number;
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
  largestCrit?: number;
  firstBlood?: boolean;
  win: boolean;
  items: number[];
  trinket?: number;
  spell1Id: number;
  spell2Id: number;
  perkPrimaryId?: number;
  perkSubStyle?: number;
  augments?: number[];
  role: string | null;
  isSelf: boolean;
  killParticipation?: number;
  damageShare?: number;
  score?: number;
  mvp?: boolean;
  svp?: boolean;
};

export type MatchDetailTeam = {
  teamId: number;
  win: boolean;
  kills: number;
  deaths: number;
  assists: number;
  totalDamage: number;
  totalGold: number;
  towerKills?: number;
  inhibitorKills?: number;
  dragonKills?: number;
  baronKills?: number;
  riftHeraldKills?: number;
  hordeKills?: number;
  firstBlood?: boolean;
  firstTower?: boolean;
  firstDragon?: boolean;
  firstBaron?: boolean;
  firstInhibitor?: boolean;
  bans?: number[];
  players: MatchParticipant[];
};

export type MatchDetail = {
  gameId: number;
  mode: string;
  queueId: number;
  mapId?: number;
  gameVersion?: string;
  endedInSurrender?: boolean;
  endedInEarlySurrender?: boolean;
  durationSeconds: number;
  playedAtMs: number;
  teams: MatchDetailTeam[];
};

export type TimelinePoint = {
  minute: number;
  blueGold: number;
  redGold: number;
  goldDiff: number;
  blueKills: number;
  redKills: number;
};

export type TimelineKeyEvent = {
  timestampMs: number;
  minute: number;
  kind: string;
  teamId: number;
  title: string;
  detail: string;
};

export type MatchTimeline = {
  gameId: number;
  frames: TimelinePoint[];
  events: TimelineKeyEvent[];
  peakBlueLead: number;
  peakRedLead: number;
};

export type GameAssetEntry = {
  name: string;
  iconPath: string;
};

export type GameAssetMaps = {
  items: Record<string, GameAssetEntry>;
  spells: Record<string, GameAssetEntry>;
  perks: Record<string, GameAssetEntry>;
  augments: Record<string, GameAssetEntry>;
};

export type OngoingMatchChip = {
  gameId: number;
  championId: number;
  result: "win" | "loss" | "remake";
  kills: number;
  deaths: number;
  assists: number;
};

export type OngoingPlayer = {
  puuid: string;
  gameName: string;
  tagLine: string;
  iconPath: string | null;
  championId: number | null;
  championName: string | null;
  position: string | null;
  isSelf: boolean;
  rankLabel: string;
  winRate: number | null;
  wins: number;
  losses: number;
  avgKda: number | null;
  streak: number;
  score: number | null;
  premadeGroup: string | null;
  tags: string[];
  saved: SavedPlayer | null;
  encounteredCount: number;
  recentGames: OngoingMatchChip[];
  privacy: string;
};

export type OngoingGameSnapshot = {
  active: boolean;
  phase: string;
  stageLabel: string;
  gameId: number | null;
  queueId: number | null;
  selfPuuid: string;
  canSendChat: boolean;
  myTeam: OngoingPlayer[];
  enemyTeam: OngoingPlayer[];
  updatedAtMs: number;
};

export type PositionKey = "default" | "top" | "jungle" | "middle" | "bottom" | "utility";

export type PositionChampions = Record<PositionKey, number[]>;

export type AutoSelectStrategy = "show-and-lock-in" | "just-show" | "lock-in-immediately";

export type AutoSelectConfig = {
  pickEnabled: boolean;
  pickStrategy: AutoSelectStrategy;
  pickDelaySeconds: number;
  showIntent: boolean;
  ignoreTeammateIntent: boolean;
  pickChampions: PositionChampions;
  banEnabled: boolean;
  banStrategy: AutoSelectStrategy;
  banDelaySeconds: number;
  banAvoidTeammateIntent: boolean;
  banChampions: PositionChampions;
  benchEnabled: boolean;
  benchDelaySeconds: number;
  benchChampions: number[];
  benchAutoAcceptTrade: boolean;
};

export type AutoSelectSnapshot = {
  config: AutoSelectConfig;
  pausedThisGame: boolean;
  revision: number;
  logs: Array<Omit<AssistantLog, "time"> & { timestampMs: number }>;
};

export type AutoGameflowConfig = {
  autoHonorEnabled: boolean;
  autoHonorStrategy: "random-teammate" | "opt-out";
  autoPlayAgainEnabled: boolean;
  autoMatchmakingEnabled: boolean;
  autoMatchmakingDelaySeconds: number;
  autoMatchmakingMinMembers: number;
  autoReconnectEnabled: boolean;
  autoInvitationMode: "off" | "accept-all" | "decline-all";
};

export type AutoGameflowSnapshot = {
  config: AutoGameflowConfig;
  revision: number;
  logs: Array<Omit<AssistantLog, "time"> & { timestampMs: number }>;
};

export type ChampionCatalogItem = {
  id: number;
  name: string;
};

export type ChampionRunesPreset = {
  name: string;
  primaryStyleId: number;
  subStyleId: number;
  selectedPerkIds: number[];
};

export type SummonerSpellsPreset = {
  spell1Id: number;
  spell2Id: number;
};

export type ChampionPresetEntry = {
  championId: number;
  mode: string;
  runes: ChampionRunesPreset | null;
  spells: SummonerSpellsPreset | null;
};

export type AutoChampConfigData = {
  enabled: boolean;
  presets: Record<string, ChampionPresetEntry>;
};

export type AutoChampConfigSnapshot = {
  data: AutoChampConfigData;
  revision: number;
  logs: Array<Omit<AssistantLog, "time"> & { timestampMs: number }>;
};

export type LiveRespawnInfo = {
  isDead: boolean;
  respawnTimer: number;
  championName: string;
};

export type LiveSpellInfo = {
  name: string;
  rawKey: string;
  baseCd: number;
  effectiveCd: number;
};

export type LiveEnemyPlayer = {
  summonerName: string;
  championName: string;
  isDead: boolean;
  respawnTimer: number;
  hasIonianBoots: boolean;
  hasCosmicInsight: boolean;
  spell1: LiveSpellInfo;
  spell2: LiveSpellInfo;
};

export type LiveGameTimerSnapshot = {
  inGame: boolean;
  gameTimeSeconds: number;
  gameMode: string;
  selfRespawn: LiveRespawnInfo | null;
  enemies: LiveEnemyPlayer[];
};

export type FriendItem = {
  id: string;
  puuid: string;
  gameName: string;
  tagLine: string;
  availability: string;
  groupName: string;
  note: string;
};

export type ClaimRewardsResult = {
  claimedGrants: number;
  viewedMissions: number;
};

export type SettingsFileStatus = {
  found: boolean;
  readonly: boolean;
  path: string | null;
};

export type DailyLimitPlan = {
  date: string;
  maxGames: number;
  lockedAtMs: number;
};

export type DailyLimitLog = {
  id: string;
  timestampMs: number;
  action: string;
  detail: string;
  status: "success" | "pending" | "error";
};

export type DailyLimitSnapshot = {
  enabled: boolean;
  today: string;
  todayPlan: DailyLimitPlan | null;
  plans: DailyLimitPlan[];
  canDisable: boolean;
  canExitApp: boolean;
  guardActive: boolean;
  playedToday: number;
  inActiveGame: boolean;
  limitReached: boolean;
  exceeded: boolean;
  dataSynced: boolean;
  summonerName: string | null;
  lastSyncMs: number | null;
  lastKillMs: number | null;
  revision: number;
  logs: DailyLimitLog[];
};

export type DailyLimitTriggeredEvent = {
  date: string;
  playedToday: number;
  maxGames: number;
  reason: string;
};

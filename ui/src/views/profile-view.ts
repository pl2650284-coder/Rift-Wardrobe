import type {
  GameAssetMaps,
  MatchDetail,
  MatchTimeline,
  PlayerDetail,
  ProfileChampionStat,
  ProfileModeFilter,
  ProfileSummary,
  RecentGame,
} from "../data/types";
import { matchesModeFilter } from "../services/profile";
import {
  renderMatchDetailDrawer,
  renderPlayerDetailView,
  type MatchDetailTab,
} from "./player-detail-view";

export type OpenPlayerTab = {
  puuid: string;
  label: string;
  detail: PlayerDetail | null;
  loading: boolean;
  loadingMore?: boolean;
  hasMore?: boolean;
  error: string | null;
};

export type ProfileSideTab = "trend" | "mastery" | "roles";
export type ProfileChampSort = "games" | "winRate" | "kda" | "damage";

export type IconRenderers = {
  renderChampionIcon: (id: number | undefined, name: string, color: string, extraClass?: string) => string;
  renderAssetIcon: (kind: "item" | "spell" | "perk" | "augment", id: number, extraClass?: string) => string;
};

export type ProfileViewProps = {
  isTauri: boolean;
  connected: boolean;
  profileData: ProfileSummary | null;
  profileLoading: boolean;
  profileLoadingMore: boolean;
  profileHasMore: boolean;
  profileError: string | null;
  profileModeFilter: ProfileModeFilter;
  profileExpandedMatchId: string | null;
  profileTrendMetric: "winRate" | "kda";
  profileSideTab: ProfileSideTab;
  profileMoreDataOpen: boolean;
  profileChampSort: ProfileChampSort;
  favoritesCount: number;
  activePlayerTab: string;
  openPlayerTabs: OpenPlayerTab[];
  matchDetailOpen: boolean;
  matchDetailLoading: boolean;
  matchDetailError: string | null;
  matchDetail: MatchDetail | null;
  matchDetailTab: MatchDetailTab;
  matchTimeline: MatchTimeline | null;
  matchTimelineLoading: boolean;
  matchTimelineError: string | null;
  gameAssetMaps: GameAssetMaps;
  escape: (value: string) => string;
  icon: (name: string, size?: number) => string;
  formatTime: (timestamp: number) => string;
  renderChampionIcon: IconRenderers["renderChampionIcon"];
  renderAssetIcon: IconRenderers["renderAssetIcon"];
};

const MODE_FILTERS: Array<{ id: ProfileModeFilter; label: string }> = [
  { id: "all", label: "全部" },
  { id: "ranked", label: "排位" },
  { id: "aram", label: "大乱斗" },
  { id: "hextech", label: "海克斯" },
  { id: "other", label: "其他" },
];

function formatCompact(n: number): string {
  if (n >= 10_000) return `${(n / 1000).toFixed(1)}k`;
  if (n >= 1_000) return `${(n / 1000).toFixed(1)}k`;
  return String(Math.round(n));
}

function formatPoints(points: number): string {
  if (points >= 10_000) return `${(points / 10_000).toFixed(1)} 万`;
  return String(points);
}

function multiKillBadge(largest: number): string {
  if (largest >= 5) return `<span class="mp-badge mp-badge--penta">五杀</span>`;
  if (largest === 4) return `<span class="mp-badge mp-badge--quadra">四杀</span>`;
  if (largest === 3) return `<span class="mp-badge mp-badge--triple">三杀</span>`;
  return "";
}

function renderItemStrip(
  items: number[],
  trinket: number,
  renderAssetIcon: IconRenderers["renderAssetIcon"],
): string {
  const mainSlots = Array.from({ length: 6 }, (_, idx) => {
    const id = items[idx] ?? 0;
    return id > 0
      ? renderAssetIcon("item", id, "mp-item-slot")
      : `<span class="mp-item-slot mp-item-slot--empty" aria-hidden="true"></span>`;
  }).join("");
  const trinketSlot = trinket > 0
    ? renderAssetIcon("item", trinket, "mp-item-slot mp-item-slot--trinket")
    : `<span class="mp-item-slot mp-item-slot--trinket mp-item-slot--empty" aria-hidden="true"></span>`;
  return `<div class="mp-items">${mainSlots}${trinketSlot}</div>`;
}

function renderMatchRow(
  game: RecentGame,
  isOpen: boolean,
  escape: (v: string) => string,
  renderChampionIcon: IconRenderers["renderChampionIcon"],
  renderAssetIcon: IconRenderers["renderAssetIcon"],
): string {
  const resultLabel = game.result === "win" ? "胜" : game.result === "remake" ? "重" : "负";
  const matchAttr = game.gameId
    ? `data-match-detail="${game.gameId}"`
    : `data-profile-match="${escape(game.id)}" aria-expanded="${isOpen}"`;
  const levelBadge = game.champLevel && game.champLevel > 0
    ? `<span class="mp-champ-lvl num">${game.champLevel}</span>`
    : "";
  const spellsHtml = game.spell1Id || game.spell2Id
    ? `<div class="mp-spells">${game.spell1Id ? renderAssetIcon("spell", game.spell1Id, "mp-spell-icon") : ""}${game.spell2Id ? renderAssetIcon("spell", game.spell2Id, "mp-spell-icon") : ""}</div>`
    : "";
  const badges = [
    multiKillBadge(game.largestMultiKill),
    game.firstBlood ? `<span class="mp-badge mp-badge--fb">一血</span>` : "",
  ].filter(Boolean).join("");
  const metaParts = [game.mode, game.role].filter(Boolean).map((p) => escape(p!)).join(" · ");
  const hasStats = game.damage > 0 || game.gold > 0;
  const kdaText = game.deaths === 0 ? "完美" : `${game.kdaRatio.toFixed(1)} KDA`;

  return `<button class="mp-match-row ${game.result}" ${matchAttr}>
    <span class="mp-res-bar"></span>
    <div class="mp-m-champ-wrap">
      <div class="mp-m-avatar">${renderChampionIcon(game.championId, game.champion, "var(--surface)")}${levelBadge}</div>
      ${spellsHtml}
    </div>
    <div class="mp-m-info">
      <div class="mp-m-title-row">
        <span class="mp-m-name">${escape(game.champion)}</span>
        ${badges}
      </div>
      <div class="mp-m-sub">${metaParts}</div>
    </div>
    <div class="mp-m-kda-col num">
      <div class="mp-m-kda">${escape(game.kda)}</div>
      <div class="mp-m-sub">${kdaText} · 补刀 ${game.cs} (${game.csPerMin}/分)</div>
    </div>
    <div class="mp-m-build">
      ${renderItemStrip(game.items, game.trinket, renderAssetIcon)}
      ${hasStats ? `<div class="mp-m-sub num">${game.damage > 0 ? `伤 ${formatCompact(game.damage)}` : ""}${game.damage > 0 && game.gold > 0 ? " · " : ""}${game.gold > 0 ? `金 ${formatCompact(game.gold)}` : ""}</div>` : ""}
    </div>
    <span class="mp-res-pill">${resultLabel}</span>
    <div class="mp-m-time num"><div class="mp-m-dur">${escape(game.duration)}</div><div>${escape(game.playedAt)}</div></div>
  </button>${!game.gameId && isOpen ? `<div class="mp-match-detail"><span>${escape(game.champion)} · ${escape(game.mode)} · KDA ${escape(game.kda)} · 补刀 ${game.cs}</span><span class="num">时长 ${escape(game.duration)} · ${escape(game.playedAt)}</span></div>` : ""}`;
}

function buildFilteredChampionStats(games: RecentGame[], sortBy: ProfileChampSort): ProfileChampionStat[] {
  const completed = games.filter((g) => g.result !== "remake");
  const grouped = new Map<string, RecentGame[]>();
  for (const g of completed) {
    const key = String(g.championId ?? g.champion);
    const list = grouped.get(key) ?? [];
    list.push(g);
    grouped.set(key, list);
  }
  const rows: ProfileChampionStat[] = [...grouped.values()].map((list) => {
    const n = list.length;
    const wins = list.filter((g) => g.result === "win").length;
    const tk = list.reduce((s, g) => s + g.kills, 0);
    const td = list.reduce((s, g) => s + g.deaths, 0);
    const ta = list.reduce((s, g) => s + g.assists, 0);
    return {
      championId: list[0].championId,
      name: list[0].champion,
      role: list[0].role ?? "",
      games: n,
      wins,
      winRate: Math.round((wins / n) * 100),
      avgKda: Math.round(((tk + ta) / Math.max(td, 1)) * 10) / 10,
      avgKills: Math.round((tk / n) * 10) / 10,
      avgDeaths: Math.round((td / n) * 10) / 10,
      avgAssists: Math.round((ta / n) * 10) / 10,
      avgDamage: Math.round(list.reduce((s, g) => s + g.damage, 0) / n),
      avgCsPerMin: Math.round((list.reduce((s, g) => s + g.csPerMin, 0) / n) * 10) / 10,
      avgGold: Math.round(list.reduce((s, g) => s + g.gold, 0) / n),
      color: "var(--surface)",
    };
  });
  return rows.sort((a, b) => {
    if (sortBy === "winRate") return b.winRate - a.winRate || b.games - a.games;
    if (sortBy === "kda") return b.avgKda - a.avgKda || b.games - a.games;
    if (sortBy === "damage") return b.avgDamage - a.avgDamage || b.games - a.games;
    return b.games - a.games || b.winRate - a.winRate;
  });
}

function renderMoreDataView(
  data: ProfileSummary,
  props: Pick<
    ProfileViewProps,
    | "profileModeFilter"
    | "profileLoadingMore"
    | "profileHasMore"
    | "profileChampSort"
    | "favoritesCount"
    | "escape"
    | "icon"
    | "renderChampionIcon"
  >,
): string {
  const {
    profileModeFilter,
    profileLoadingMore,
    profileHasMore,
    profileChampSort,
    favoritesCount,
    escape,
    icon,
    renderChampionIcon,
  } = props;
  const filtered = data.recentGames.filter((g) => matchesModeFilter(g, profileModeFilter));
  const completed = filtered.filter((g) => g.result !== "remake");
  const n = completed.length;
  const sum = (fn: (g: RecentGame) => number) => completed.reduce((acc, g) => acc + fn(g), 0);
  const avg = (fn: (g: RecentGame) => number) => (n ? sum(fn) / n : 0);
  const totalMinutes = Math.max(1, sum((g) => g.durationSeconds) / 60);

  const avgDamage = Math.round(avg((g) => g.damage));
  const dmgPerMin = n ? Math.round(sum((g) => g.damage) / totalMinutes) : 0;
  const maxDamage = n ? Math.max(...completed.map((g) => g.damage)) : 0;
  const phys = sum((g) => g.physicalDamage);
  const mag = sum((g) => g.magicDamage);
  const tru = sum((g) => g.trueDamage);
  const dmgTypeTotal = Math.max(1, phys + mag + tru);
  const physPct = Math.round((phys / dmgTypeTotal) * 100);
  const magPct = Math.round((mag / dmgTypeTotal) * 100);
  const truePct = Math.max(0, 100 - physPct - magPct);

  const avgGold = Math.round(avg((g) => g.gold));
  const goldPerMin = n ? Math.round(sum((g) => g.gold) / totalMinutes) : 0;
  const avgCs = Math.round(avg((g) => g.cs));
  const avgCsMin = n ? (sum((g) => g.cs) / totalMinutes).toFixed(1) : "—";

  const avgTaken = Math.round(avg((g) => g.damageTaken));
  const avgMitigated = Math.round(avg((g) => g.damageMitigated));
  const avgHeal = Math.round(avg((g) => g.totalHeal));
  const avgCc = Math.round(avg((g) => g.ccTime));

  const avgVision = n ? avg((g) => g.visionScore).toFixed(1) : "—";
  const avgWardsPlaced = n ? avg((g) => g.wardsPlaced).toFixed(1) : "0";
  const avgWardsKilled = n ? avg((g) => g.wardsKilled).toFixed(1) : "0";
  const avgControl = n ? avg((g) => g.controlWards).toFixed(1) : "0";
  const avgTurret = Math.round(avg((g) => g.turretDamage));
  const avgObj = Math.round(avg((g) => g.objectiveDamage));

  const doubles = sum((g) => g.doubleKills);
  const triples = sum((g) => g.tripleKills);
  const quadras = sum((g) => g.quadraKills);
  const pentas = sum((g) => g.pentaKills);
  const firstBloods = completed.filter((g) => g.firstBlood).length;
  const bestSpree = n ? Math.max(...completed.map((g) => g.largestKillingSpree)) : 0;

  const champRows = buildFilteredChampionStats(filtered, profileChampSort);
  const ranks = data.ranks.length ? data.ranks : (data.rank ? [data.rank] : []);
  const count = (v: number | null) => (v === null ? "—" : String(v));

  return `
    <div class="mp-more-page">
      <header class="mp-more-head">
        <div class="mp-more-head-left">
          <button class="secondary-button mp-back-btn" data-action="close-more-data">
            ${icon("chevron-left", 15)}<span>返回主页</span>
          </button>
          <div>
            <h1>详细生涯数据</h1>
            <span class="mp-sec-note num">${escape(data.summoner.name)}${data.summoner.tag ? `#${escape(data.summoner.tag)}` : ""} · 当前样本 ${n} 场（已加载 ${data.matchCount} 场）</span>
          </div>
        </div>
        <div class="mp-more-head-right">
          <div class="mp-seg" role="tablist" aria-label="按模式筛选">
            ${MODE_FILTERS.map((m) => `<button class="${profileModeFilter === m.id ? "is-active" : ""}" data-profile-mode="${m.id}">${m.label}</button>`).join("")}
          </div>
          ${profileHasMore ? `<button class="secondary-button" data-action="profile-load-more" ${profileLoadingMore ? "disabled" : ""}>${profileLoadingMore ? "加载中..." : "加载更多 (+20场)"}</button>` : ""}
        </div>
      </header>

      <section class="mp-more-ranks" aria-label="全队列段位">
        ${ranks.length ? ranks.map((r) => `
          <article class="mp-rank-card">
            <div class="mp-rank-card-top">
              <span class="mp-rank-queue">${escape(r.queue)}</span>
              <strong class="mp-rank-tier">${escape(r.tier)} ${escape(r.division)}</strong>
            </div>
            <div class="mp-rank-card-sub num">
              ${r.ranked ? `<span>${r.points} LP</span><span>${r.wins}胜 ${r.losses}负</span><span>胜率 ${r.winRate ?? 0}%</span>` : `<span>尚未定级</span><span>${r.wins}胜 ${r.losses}负</span>`}
            </div>
            ${r.winRate !== null ? `<div class="mp-track"><div class="mp-fill" style="width:${r.winRate}%"></div></div>` : ""}
          </article>
        `).join("") : `<article class="mp-rank-card"><span class="mp-sec-note">排位数据暂不可用</span></article>`}
        <article class="mp-rank-card">
          <div class="mp-rank-card-top">
            <span class="mp-rank-queue">账号资产</span>
            <strong class="mp-rank-tier num">${count(data.assets.skinsOwned)} 皮肤</strong>
          </div>
          <div class="mp-rank-card-sub num">
            <span>英雄 ${count(data.assets.championsOwned)}/${count(data.assets.championsTotal)}</span>
            <span>皮肤总池 ${count(data.assets.skinsTotal)}</span>
            <span>收藏 ${favoritesCount}</span>
          </div>
        </article>
      </section>

      <section class="mp-more-grid" aria-label="深度战斗数据">
        <article class="mp-stat-card">
          <h3>输出能力</h3>
          <div class="mp-stat-kv-grid num">
            <div><span>场均伤害</span><strong>${n ? formatCompact(avgDamage) : "—"}</strong></div>
            <div><span>分均伤害</span><strong>${n ? dmgPerMin : "—"}</strong></div>
            <div><span>单场最高</span><strong>${n ? formatCompact(maxDamage) : "—"}</strong></div>
          </div>
          ${phys + mag + tru > 0 ? `<div class="mp-dmg-mix">
            <div class="mp-dmg-mix-bar" title="物理 ${physPct}% · 魔法 ${magPct}% · 真实 ${truePct}%">
              <span class="is-phys" style="width:${physPct}%"></span>
              <span class="is-mag" style="width:${magPct}%"></span>
              <span class="is-true" style="width:${truePct}%"></span>
            </div>
            <div class="mp-dmg-mix-legend num">
              <span><i class="is-phys"></i>物理 ${physPct}%</span>
              <span><i class="is-mag"></i>魔法 ${magPct}%</span>
              <span><i class="is-true"></i>真实 ${truePct}%</span>
            </div>
          </div>` : ""}
        </article>

        <article class="mp-stat-card">
          <h3>发育与经济</h3>
          <div class="mp-stat-kv-grid num">
            <div><span>场均经济</span><strong>${n ? formatCompact(avgGold) : "—"}</strong></div>
            <div><span>分均经济</span><strong>${n ? goldPerMin : "—"}</strong></div>
            <div><span>场均补刀</span><strong>${n ? avgCs : "—"}</strong></div>
            <div><span>分均补刀</span><strong>${avgCsMin}</strong></div>
          </div>
        </article>

        <article class="mp-stat-card">
          <h3>生存与团战</h3>
          <div class="mp-stat-kv-grid num">
            <div><span>场均承伤</span><strong>${n ? formatCompact(avgTaken) : "—"}</strong></div>
            <div><span>伤害减免</span><strong>${n ? formatCompact(avgMitigated) : "—"}</strong></div>
            <div><span>场均治疗</span><strong>${n ? formatCompact(avgHeal) : "—"}</strong></div>
            <div><span>场均控制</span><strong>${n ? `${avgCc}s` : "—"}</strong></div>
          </div>
        </article>

        <article class="mp-stat-card">
          <h3>视野、推进与高光</h3>
          <div class="mp-stat-kv-grid num">
            <div><span>场均视野分</span><strong>${avgVision}</strong></div>
            <div><span>插/排/真眼</span><strong>${avgWardsPlaced}/${avgWardsKilled}/${avgControl}</strong></div>
            <div><span>对塔 / 战略点</span><strong>${n ? `${formatCompact(avgTurret)} / ${formatCompact(avgObj)}` : "—"}</strong></div>
            <div><span>一血 / 最高连杀</span><strong>${firstBloods} 次 / ${bestSpree} 杀</strong></div>
          </div>
          <div class="mp-multi-strip num">
            <span>双杀 <strong>${doubles}</strong></span>
            <span>三杀 <strong>${triples}</strong></span>
            <span>四杀 <strong>${quadras}</strong></span>
            <span>五杀 <strong>${pentas}</strong></span>
          </div>
        </article>
      </section>

      <section class="mp-more-bottom">
        <div class="mp-more-table-wrap">
          <div class="mp-sec-head">
            <h2>近期英雄战绩表（${champRows.length} 位）</h2>
            <div class="mp-seg" role="tablist" aria-label="排序方式">
              ${([
                ["games", "场次"],
                ["winRate", "胜率"],
                ["kda", "KDA"],
                ["damage", "均伤"],
              ] as const).map(([id, label]) => `<button class="${profileChampSort === id ? "is-active" : ""}" data-profile-champ-sort="${id}">${label}</button>`).join("")}
            </div>
          </div>
          ${champRows.length ? `<div class="mp-champ-table">
            <div class="mp-ct-head">
              <span>英雄</span><span>场次</span><span>胜率</span><span>KDA</span><span>均伤</span><span>刀/分</span><span>均金</span>
            </div>
            ${champRows.map((c) => `<div class="mp-ct-row" data-flip-key="champ-${c.championId ?? escape(c.name)}">
              <div class="mp-ct-champ">
                ${renderChampionIcon(c.championId, c.name, "var(--surface)")}
                <div><strong>${escape(c.name)}</strong>${c.role ? `<small>${escape(c.role)}</small>` : ""}</div>
              </div>
              <span class="num">${c.games} 场</span>
              <div class="mp-ct-wr num"><strong>${c.winRate}%</strong><small>${c.wins}胜${c.games - c.wins}负</small></div>
              <div class="mp-ct-kda num"><strong>${c.avgKda.toFixed(1)}</strong><small>${c.avgKills}/${c.avgDeaths}/${c.avgAssists}</small></div>
              <span class="num">${c.avgDamage > 0 ? formatCompact(c.avgDamage) : "—"}</span>
              <span class="num">${c.avgCsPerMin}</span>
              <span class="num">${c.avgGold > 0 ? formatCompact(c.avgGold) : "—"}</span>
            </div>`).join("")}
          </div>` : `<div class="empty-state"><span>当前筛选下暂无英雄数据</span></div>`}
        </div>

        <aside class="mp-more-mastery">
          <div class="mp-sec-head">
            <h2>英雄熟练度总榜</h2>
            <span class="mp-sec-note num">Top ${data.mastery.length}</span>
          </div>
          <div class="mp-champ-list">
            ${data.mastery.length ? data.mastery.map((item) => `<div class="mp-champ-row">
              ${renderChampionIcon(item.championId, item.championName, "var(--surface)")}
              <div><div class="mp-c-name">${escape(item.championName)}</div><div class="mp-c-games num">Lv.${item.level}</div></div>
              <div></div>
              <div class="mp-c-wr num">${formatPoints(item.points)}</div>
            </div>`).join("") : `<div class="empty-state"><span>暂无熟练度记录</span></div>`}
          </div>
        </aside>
      </section>
    </div>
  `;
}

export function renderProfileView({
  isTauri,
  connected,
  profileData,
  profileLoading,
  profileLoadingMore,
  profileHasMore,
  profileError,
  profileModeFilter,
  profileExpandedMatchId,
  profileTrendMetric,
  profileSideTab,
  profileMoreDataOpen,
  profileChampSort,
  favoritesCount,
  activePlayerTab,
  openPlayerTabs,
  matchDetailOpen,
  matchDetailLoading,
  matchDetailError,
  matchDetail,
  matchDetailTab,
  matchTimeline,
  matchTimelineLoading,
  matchTimelineError,
  gameAssetMaps,
  escape,
  icon,
  formatTime,
  renderChampionIcon,
  renderAssetIcon,
}: ProfileViewProps): string {
  const drawers = renderMatchDetailDrawer({
    open: matchDetailOpen,
    loading: matchDetailLoading,
    error: matchDetailError,
    detail: matchDetail,
    activeTab: matchDetailTab,
    timeline: matchTimeline,
    timelineLoading: matchTimelineLoading,
    timelineError: matchTimelineError,
    assetMaps: gameAssetMaps,
    escape,
    icon,
    renderChampionIcon,
    renderAssetIcon,
  });

  // Only show the player tabs strip when at least one searched player tab is open.
  const playerBar = openPlayerTabs.length > 0
    ? `<div class="mp-player-bar">
        <div class="mp-tabs" role="tablist" aria-label="战绩标签页">
          <button class="mp-tab ${activePlayerTab === "self" ? "is-active" : ""}" data-player-tab="self">我的战绩</button>
          ${openPlayerTabs.map((tab) => `<span class="mp-tab-wrap ${activePlayerTab === tab.puuid ? "is-active" : ""}">
            <button class="mp-tab" data-player-tab="${escape(tab.puuid)}">${escape(tab.label)}</button>
            <button class="mp-tab-close" data-close-player-tab="${escape(tab.puuid)}" aria-label="关闭 ${escape(tab.label)}">${icon("x", 12)}</button>
          </span>`).join("")}
        </div>
      </div>`
    : "";

  if (activePlayerTab !== "self") {
    const activeTab = openPlayerTabs.find((t) => t.puuid === activePlayerTab);
    if (activeTab) {
      return `<div class="minimal-profile">${playerBar}${renderPlayerDetailView({
        detail: activeTab.detail,
        loading: activeTab.loading,
        loadingMore: Boolean(activeTab.loadingMore),
        hasMore: activeTab.hasMore !== false,
        error: activeTab.error,
        puuid: activeTab.puuid,
        escape,
        icon,
        renderChampionIcon,
        renderAssetIcon,
      })}</div>${drawers}`;
    }
  }

  if (profileLoading && !profileData) {
    return `<div class="loading-panel"><span class="loading-spinner">${icon("loader-circle", 22)}</span><strong>正在加载召唤师数据</strong><span>正在整理最近对局与资产信息</span></div>`;
  }
  if (!profileData) {
    return `<div class="minimal-profile">${playerBar}<div class="loading-panel" role="status">${icon(connected ? "circle-user" : "wifi", 28)}<strong>${connected ? "暂时无法读取个人信息" : "等待英雄联盟客户端"}</strong><span>${escape(profileError ?? "请启动并登录客户端，连接成功后会自动加载。")}</span><button class="secondary-button" data-action="${connected ? "profile-refresh" : "refresh"}">${icon("refresh-ccw", 15)}${connected ? "重试读取" : "重新连接"}</button></div></div>${drawers}`;
  }

  const data = profileData;

  if (profileMoreDataOpen) {
    return `<div class="minimal-profile">${playerBar}${renderMoreDataView(data, {
      profileModeFilter,
      profileLoadingMore,
      profileHasMore,
      profileChampSort,
      favoritesCount,
      escape,
      icon,
      renderChampionIcon,
    })}</div>${drawers}`;
  }

  const percent = (value: number | null): string => (value === null ? "—" : `${value}%`);
  const count = (value: number | null): string => (value === null ? "—" : String(value));
  const ranks = data.ranks.length ? data.ranks : (data.rank ? [data.rank] : []);
  const gamesEmpty = data.matchHistoryAvailable ? "暂无近期对局，完成游戏后刷新查看" : "对局记录暂不可用，请稍后刷新";
  const refreshDisabled = profileLoading ? "disabled" : "";
  const filteredGames = data.recentGames.filter((g) => matchesModeFilter(g, profileModeFilter));
  const completedAll = data.recentGames.filter((g) => g.result !== "remake");
  const winsRecent = completedAll.filter((g) => g.result === "win").length;
  const lossesRecent = completedAll.length - winsRecent;
  const trendValues = profileTrendMetric === "winRate" ? data.trends.winRate : data.trends.kda;
  const trendMax = profileTrendMetric === "winRate" ? 100 : Math.max(5, ...data.trends.kda.filter((v): v is number => v !== null));

  const avatarContent = data.summoner.avatarUrl
    ? `<img src="${escape(data.summoner.avatarUrl)}" alt="召唤师头像" />`
    : !isTauri
      ? `<img src="/preview/vayne-classic.jpg" alt="召唤师头像" />`
      : escape(data.summoner.avatarLabel);

  const streakBadge = data.streak >= 3
    ? `<span class="mp-streak mp-streak--win">${data.streak}连胜</span>`
    : data.streak <= -3
      ? `<span class="mp-streak mp-streak--loss">${-data.streak}连败</span>`
      : "";

  const displayKda = data.avgKda ?? data.trends.averageKda;

  return `
    <div class="minimal-profile">
      ${playerBar}
      ${data.warnings.length ? `<div class="profile-notice" role="status">${icon("info", 16)}<span>${data.warnings.map(escape).join("；")}。可稍后刷新重试。</span></div>` : ""}

      <section class="mp-hero" aria-label="召唤师概览">
        <div class="mp-identity">
          <div class="mp-avatar">${avatarContent}</div>
          <div>
            <div class="mp-name-row">
              <h1>${escape(data.summoner.name)}</h1>
              ${data.summoner.tag ? `<span class="mp-tag">#${escape(data.summoner.tag)}</span>` : ""}
              ${streakBadge}
            </div>
            <div class="mp-meta num">
              <span>${escape(data.summoner.region)}</span>
              <span>Lv. ${data.summoner.level}</span>
              ${data.preferredRole ? `<span>常用${escape(data.preferredRole.name)} (${data.preferredRole.share}%)</span>` : ""}
              <span>${data.source === "demo" ? "演示数据" : `更新于 ${formatTime(data.updatedAtMs)}`}</span>
            </div>
          </div>
        </div>
        <div class="mp-rank-wrap">
          <div class="mp-ranks-inline">
            ${ranks.length ? ranks.slice(0, 2).map((r) => `
              <div class="mp-rank ${r.ranked ? "" : "is-unranked"}">
                <strong>${escape(r.queue)} · ${escape(r.tier)} ${escape(r.division)}</strong>
                <span class="num">${r.ranked ? `${r.points} LP · ${r.wins}胜${r.losses}负 · ${percent(r.winRate)}` : `尚未定级 · ${r.wins}胜${r.losses}负`}</span>
              </div>
            `).join("") : `<div class="mp-rank is-unranked"><strong>排位暂不可用</strong><span>请稍后刷新</span></div>`}
          </div>
          <div class="mp-hero-actions">
            <button class="secondary-button mp-more-btn" data-action="open-more-data">${icon("bar-chart-3", 14)}<span>更多数据</span></button>
            <button class="icon-button" data-action="profile-refresh" ${refreshDisabled} aria-busy="${profileLoading}" title="刷新战绩" aria-label="刷新战绩">${icon("refresh-cw", 15)}</button>
          </div>
        </div>
      </section>

      <section class="mp-metrics mp-metrics--dense" aria-label="关键统计">
        <div class="mp-metric">
          <span class="mp-metric-k">近期胜率</span>
          <div class="mp-metric-v num">${percent(data.recentWinRate)}${data.recentWinRateSampleSize ? `<span>${winsRecent}胜 ${lossesRecent}负</span>` : ""}</div>
        </div>
        <div class="mp-metric">
          <span class="mp-metric-k">场均 KDA</span>
          <div class="mp-metric-v num">${displayKda !== null ? displayKda.toFixed(1) : "—"}${data.recentWinRateSampleSize ? `<span>${data.avgKills}/${data.avgDeaths}/${data.avgAssists}</span>` : ""}</div>
        </div>
        <div class="mp-metric">
          <span class="mp-metric-k">综合评分</span>
          <div class="mp-metric-v num">${data.score !== null ? data.score : "—"}${data.matchCount ? `<span>近 ${data.matchCount} 场</span>` : ""}</div>
        </div>
        <div class="mp-metric">
          <span class="mp-metric-k">发育 / 输出</span>
          <div class="mp-metric-v num">${data.avgDamage !== null ? formatCompact(data.avgDamage) : "—"}${data.avgCsPerMin !== null ? `<span>${data.avgCsPerMin} 刀/分</span>` : ""}</div>
        </div>
        <div class="mp-metric">
          <span class="mp-metric-k">英雄 / 皮肤</span>
          <div class="mp-metric-v num">${count(data.assets.skinsOwned)}<span>/${count(data.assets.skinsTotal)} · 英雄 ${count(data.assets.championsOwned)}</span></div>
        </div>
      </section>

      <section class="mp-body">
        <div>
          <div class="mp-sec-head">
            <div class="mp-sec-title-group">
              <h2>最近对局</h2>
              <span class="mp-sec-note num">已加载 ${data.matchCount} 场${filteredGames.length !== data.recentGames.length ? ` · 筛选 ${filteredGames.length} 场` : ""}</span>
            </div>
            <div class="mp-seg" role="tablist" aria-label="按模式筛选">
              ${MODE_FILTERS.map((mode) => `<button class="${profileModeFilter === mode.id ? "is-active" : ""}" data-profile-mode="${mode.id}">${mode.label}</button>`).join("")}
            </div>
          </div>
          <div class="mp-match-list">
            ${filteredGames.length ? filteredGames.map((game) => renderMatchRow(
              game,
              profileExpandedMatchId === game.id,
              escape,
              renderChampionIcon,
              renderAssetIcon,
            )).join("") : `<div class="empty-state">${icon("swords", 20)}<span>${data.recentGames.length ? "当前筛选下暂无对局" : gamesEmpty}</span></div>`}
          </div>
          ${data.recentGames.length > 0 ? `<div class="mp-load-more">
            ${profileHasMore
              ? `<button class="secondary-button mp-load-more-btn" data-action="profile-load-more" ${profileLoadingMore ? "disabled" : ""}>${profileLoadingMore ? "正在读取更多对局..." : "加载更多对局（+20 场）"}</button>`
              : `<span class="mp-sec-note">已加载全部可查询的历史对局</span>`}
          </div>` : ""}
        </div>

        <aside class="mp-side">
          <div>
            <div class="mp-sec-head">
              <h2>常用英雄</h2>
              <span class="mp-sec-note num">近 ${data.matchCount || 20} 场</span>
            </div>
            <div class="mp-champ-list">
              ${data.topChampions.length ? data.topChampions.map((champ) => `<div class="mp-champ-row">
                ${renderChampionIcon(champ.championId, champ.name, "var(--surface)")}
                <div>
                  <div class="mp-c-name">${escape(champ.name)}</div>
                  <div class="mp-c-games num">${champ.games} 场 · KDA ${champ.avgKda.toFixed(1)}</div>
                </div>
                <div class="mp-track"><div class="mp-fill" style="width:${Math.min(100, Math.max(0, champ.winRate))}%"></div></div>
                <div class="mp-c-wr num">${champ.winRate}%</div>
              </div>`).join("") : `<div class="empty-state">${icon("users", 18)}<span>${gamesEmpty}</span></div>`}
            </div>
          </div>

          <div class="mp-trend">
            <div class="mp-sec-head">
              <div class="mp-seg" role="tablist" aria-label="侧栏视图切换">
                <button class="${profileSideTab === "trend" ? "is-active" : ""}" data-profile-side="trend">近 7 天</button>
                <button class="${profileSideTab === "mastery" ? "is-active" : ""}" data-profile-side="mastery">熟练度</button>
                <button class="${profileSideTab === "roles" ? "is-active" : ""}" data-profile-side="roles">分路</button>
              </div>
              ${profileSideTab === "trend" ? `<div class="mp-seg" role="tablist" aria-label="切换趋势指标">
                <button class="${profileTrendMetric === "winRate" ? "is-active" : ""}" data-profile-trend="winRate">胜率</button>
                <button class="${profileTrendMetric === "kda" ? "is-active" : ""}" data-profile-trend="kda">KDA</button>
              </div>` : ""}
            </div>
            ${profileSideTab === "trend" ? `<div class="mp-chart">
              ${data.trends.labels.map((label, idx) => {
                const raw = trendValues[idx];
                const pct = raw === null ? 0 : Math.max(10, Math.round((raw / trendMax) * 100));
                const text = raw === null ? "" : profileTrendMetric === "winRate" ? `${raw}%` : raw.toFixed(1);
                return `<div class="mp-day">
                  <span class="mp-day-val num">${text}</span>
                  <div class="mp-day-bar-wrap"><div class="mp-day-bar" style="height:${pct}%"></div></div>
                  <span class="mp-day-lbl">${escape(label)}</span>
                </div>`;
              }).join("")}
            </div>` : profileSideTab === "mastery" ? `<div class="mp-champ-list">
              ${data.mastery.length ? data.mastery.slice(0, 5).map((m) => `<div class="mp-champ-row">
                ${renderChampionIcon(m.championId, m.championName, "var(--surface)")}
                <div><div class="mp-c-name">${escape(m.championName)}</div><div class="mp-c-games num">Lv.${m.level}</div></div>
                <div></div>
                <div class="mp-c-wr num">${formatPoints(m.points)}</div>
              </div>`).join("") : `<div class="empty-state"><span>暂无熟练度数据</span></div>`}
            </div>` : `<div class="mp-role-list">
              ${data.roleBreakdown.length ? data.roleBreakdown.map((r) => `<div class="mp-role-row">
                <span class="mp-role-name">${escape(r.name)}</span>
                <div class="mp-track"><div class="mp-fill" style="width:${r.share}%"></div></div>
                <span class="mp-role-val num">${r.share}% · 胜率 ${r.winRate}%</span>
              </div>`).join("") : `<div class="empty-state"><span>暂无峡谷分路记录</span></div>`}
            </div>`}
          </div>
        </aside>
      </section>
    </div>${drawers}`;
}

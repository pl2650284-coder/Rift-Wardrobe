import type {
  GameAssetMaps,
  MatchDetail,
  MatchDetailTeam,
  MatchParticipant,
  MatchTimeline,
  PlayerDetail,
} from "../data/types";

export const PLAYER_TAG_PRESETS = ["大腿", "靠谱", "谨慎", "拉黑"] as const;
export type MatchDetailTab = "overview" | "stats" | "timeline";

export type PlayerDetailViewProps = {
  detail: PlayerDetail | null;
  loading: boolean;
  loadingMore: boolean;
  hasMore: boolean;
  error: string | null;
  puuid: string;
  escape: (value: string) => string;
  icon: (name: string, size?: number) => string;
  renderChampionIcon: (id: number | undefined, name: string, color: string, extraClass?: string) => string;
  renderAssetIcon: (kind: "item" | "spell" | "perk" | "augment", id: number, extraClass?: string) => string;
};

function formatDuration(seconds: number): string {
  const mins = Math.floor(seconds / 60);
  const secs = String(seconds % 60).padStart(2, "0");
  return `${mins}:${secs}`;
}

function formatDate(timestampMs: number): string {
  if (!timestampMs) return "—";
  return new Intl.DateTimeFormat("zh-CN", { month: "numeric", day: "numeric", hour: "2-digit", minute: "2-digit" }).format(timestampMs);
}

function formatPoints(points: number): string {
  if (points >= 10_000) return `${(points / 10_000).toFixed(1)} 万`;
  return String(points);
}

function formatK(value: number): string {
  if (value >= 1000) return `${(value / 1000).toFixed(1)}k`;
  return String(value);
}

function formatTimestamp(ms: number): string {
  const totalSec = Math.max(0, Math.floor(ms / 1000));
  const mins = Math.floor(totalSec / 60);
  const secs = String(totalSec % 60).padStart(2, "0");
  return `${mins}:${secs}`;
}

function multiKillBadge(largest: number | undefined): string {
  if (!largest || largest < 3) return "";
  if (largest >= 5) return `<span class="mp-badge mp-badge--penta">五杀</span>`;
  if (largest === 4) return `<span class="mp-badge mp-badge--quadra">四杀</span>`;
  return `<span class="mp-badge mp-badge--triple">三杀</span>`;
}

function renderItemSlots(
  items: number[],
  trinket: number | undefined,
  renderAssetIcon: PlayerDetailViewProps["renderAssetIcon"],
  compact = false,
): string {
  const cls = compact ? "md-item-slot" : "mp-item-slot";
  const main = Array.from({ length: 6 }, (_, idx) => {
    const id = items[idx] ?? 0;
    return id > 0
      ? renderAssetIcon("item", id, cls)
      : `<span class="${cls} ${cls}--empty" aria-hidden="true"></span>`;
  }).join("");
  const tr = trinket && trinket > 0
    ? renderAssetIcon("item", trinket, `${cls} ${cls}--trinket`)
    : `<span class="${cls} ${cls}--trinket ${cls}--empty" aria-hidden="true"></span>`;
  return `<div class="${compact ? "md-items" : "mp-items"}">${main}${tr}</div>`;
}

export function renderPlayerDetailView({
  detail,
  loading,
  loadingMore,
  hasMore,
  error,
  puuid,
  escape,
  icon,
  renderChampionIcon,
  renderAssetIcon,
}: PlayerDetailViewProps): string {
  if (loading && !detail) {
    return `<div class="loading-panel"><span class="loading-spinner">${icon("loader-circle", 22)}</span><strong>正在查询玩家战绩</strong></div>`;
  }
  if (!detail) {
    return `<div class="loading-panel" role="status">${icon("circle-user", 26)}<strong>无法读取该玩家战绩</strong><span>${escape(error ?? "请确认客户端已连接")}</span><button class="secondary-button" data-player-refresh="${escape(puuid)}">重试</button></div>`;
  }

  const s = detail.summoner;
  const stats = detail.stats;
  const streakBadge = stats.streak >= 3
    ? `<span class="mp-streak mp-streak--win">${stats.streak}连胜</span>`
    : stats.streak <= -3
      ? `<span class="mp-streak mp-streak--loss">${-stats.streak}连败</span>`
      : "";

  return `
    ${detail.warnings.length ? `<div class="profile-notice" role="status">${icon("info", 16)}<span>${detail.warnings.map(escape).join("；")}</span></div>` : ""}

    <section class="mp-hero" aria-label="玩家概览">
      <div class="mp-identity">
        <div class="mp-avatar">${escape(Array.from(s.gameName).slice(0, 2).join(""))}</div>
        <div>
          <div class="mp-name-row">
            <h1>${escape(s.gameName)}</h1>
            ${s.tagLine ? `<span class="mp-tag">#${escape(s.tagLine)}</span>` : ""}
            ${streakBadge}
          </div>
          <div class="mp-meta num">
            <span>Lv. ${s.level}</span>
            ${s.privacy === "PRIVATE" ? `<span>隐藏战绩</span>` : ""}
            ${detail.encountered.length ? `<span>同局 ${detail.encountered.length} 次</span>` : ""}
          </div>
        </div>
      </div>
      <div class="mp-rank-wrap">
        <div class="mp-ranks-inline">
          ${detail.ranks.length ? detail.ranks.slice(0, 2).map((r) => `
            <div class="mp-rank ${r.ranked ? "" : "is-unranked"}">
              <strong>${escape(r.queueLabel)} · ${escape(r.tier)} ${escape(r.division)}</strong>
              <span class="num">${r.ranked ? `${r.points} LP · ${r.wins}胜${r.losses}负${r.winRate !== null ? ` · ${r.winRate}%` : ""}` : "尚未定级"}</span>
            </div>
          `).join("") : `<div class="mp-rank is-unranked"><strong>未定级</strong><span>—</span></div>`}
        </div>
        <button class="icon-button" data-player-refresh="${escape(s.puuid)}" ${loading ? "disabled" : ""} title="刷新战绩" aria-label="刷新战绩">${icon("refresh-cw", 15)}</button>
      </div>
    </section>

    <section class="mp-metrics mp-metrics--dense" aria-label="近期表现">
      <div class="mp-metric">
        <span class="mp-metric-k">近期胜率</span>
        <div class="mp-metric-v num">${stats.winRate !== null ? `${stats.winRate}%` : "—"}${stats.sampleSize ? `<span>${stats.wins}胜 ${stats.losses}负</span>` : ""}</div>
      </div>
      <div class="mp-metric">
        <span class="mp-metric-k">场均 KDA</span>
        <div class="mp-metric-v num">${stats.avgKda !== null ? stats.avgKda.toFixed(1) : "—"}<span>${stats.sampleSize ? `${stats.avgKills}/${stats.avgDeaths}/${stats.avgAssists}` : ""}</span></div>
      </div>
      <div class="mp-metric">
        <span class="mp-metric-k">综合评分</span>
        <div class="mp-metric-v num">${stats.score !== null ? stats.score : "—"}${stats.sampleSize ? `<span>近 ${stats.sampleSize} 场</span>` : ""}</div>
      </div>
    </section>

    <section class="mp-body">
      <div>
        <div class="mp-sec-head">
          <h2>最近对局</h2>
          <span class="mp-sec-note num">已加载 ${detail.matches.length} 场</span>
        </div>
        <div class="mp-match-list">
          ${detail.matches.length ? detail.matches.map((game) => {
            const resultLabel = game.result === "win" ? "胜" : game.result === "remake" ? "重" : "负";
            const mins = Math.max(1, game.durationSeconds / 60);
            const csMin = (game.cs / mins).toFixed(1);
            const kdaRatio = ((game.kills + game.assists) / Math.max(game.deaths, 1)).toFixed(1);
            const levelBadge = game.champLevel ? `<span class="mp-champ-lvl num">${game.champLevel}</span>` : "";
            const spellsHtml = game.spell1Id || game.spell2Id
              ? `<div class="mp-spells">${game.spell1Id ? renderAssetIcon("spell", game.spell1Id, "mp-spell-icon") : ""}${game.spell2Id ? renderAssetIcon("spell", game.spell2Id, "mp-spell-icon") : ""}</div>`
              : "";
            const badges = [
              multiKillBadge(game.largestMultiKill),
              game.firstBlood ? `<span class="mp-badge mp-badge--fb">一血</span>` : "",
            ].filter(Boolean).join("");
            const metaParts = [game.mode, game.role].filter(Boolean).map((p) => escape(p!)).join(" · ");
            return `<button class="mp-match-row ${game.result}" data-match-detail="${game.gameId}">
              <span class="mp-res-bar"></span>
              <div class="mp-m-champ-wrap">
                <div class="mp-m-avatar">${renderChampionIcon(game.championId, game.champion, "var(--surface)")}${levelBadge}</div>
                ${spellsHtml}
              </div>
              <div class="mp-m-info">
                <div class="mp-m-title-row"><span class="mp-m-name">${escape(game.champion)}</span>${badges}</div>
                <div class="mp-m-sub">${metaParts}</div>
              </div>
              <div class="mp-m-kda-col num">
                <div class="mp-m-kda">${game.kills} / ${game.deaths} / ${game.assists}</div>
                <div class="mp-m-sub">${game.deaths === 0 ? "完美" : `${kdaRatio} KDA`} · 补刀 ${game.cs} (${csMin}/分)</div>
              </div>
              <div class="mp-m-build">
                ${renderItemSlots(game.items, game.trinket, renderAssetIcon)}
                <div class="mp-m-sub num">伤 ${formatK(game.damage)} · 金 ${formatK(game.gold)}</div>
              </div>
              <span class="mp-res-pill">${resultLabel}</span>
              <div class="mp-m-time num"><div class="mp-m-dur">${formatDuration(game.durationSeconds)}</div><div>${formatDate(game.playedAtMs)}</div></div>
            </button>`;
          }).join("") : `<div class="empty-state">${icon("swords", 20)}<span>暂无可读取对局</span></div>`}
        </div>
        ${detail.matches.length > 0 ? `<div class="mp-load-more">
          ${hasMore
            ? `<button class="secondary-button mp-load-more-btn" data-player-load-more="${escape(s.puuid)}" ${loadingMore ? "disabled" : ""}>${loadingMore ? "正在读取更多对局..." : "加载更多对局（+20 场）"}</button>`
            : `<span class="mp-sec-note">已加载全部可查询的历史对局</span>`}
        </div>` : ""}
      </div>

      <aside class="mp-side">
        <div>
          <div class="mp-sec-head">
            <h2>英雄熟练度</h2>
          </div>
          <div class="mp-champ-list">
            ${detail.mastery.length ? detail.mastery.slice(0, 6).map((item) => `<div class="mp-champ-row">
              ${renderChampionIcon(item.championId, item.championName, "var(--surface)")}
              <div><div class="mp-c-name">${escape(item.championName)}</div><div class="mp-c-games num">Lv.${item.level}</div></div>
              <div></div>
              <div class="mp-c-wr num">${formatPoints(item.points)}</div>
            </div>`).join("") : `<div class="empty-state"><span>暂无熟练度记录</span></div>`}
          </div>
        </div>

        ${detail.encountered.length ? `<div class="mp-trend">
          <div class="mp-sec-head">
            <h2>同局记录</h2>
            <span class="mp-sec-note num">${detail.encountered.length} 场</span>
          </div>
          <div class="encountered-list">
            ${detail.encountered.slice(0, 6).map((item) => `<button class="encountered-row" data-match-detail="${item.gameId}">
              <span>${item.sameTeam ? "同队" : "对手"}</span>
              <span class="num">${formatDate(item.playedAtMs)}</span>
            </button>`).join("")}
          </div>
        </div>` : ""}
      </aside>
    </section>`;
}

function renderTeamObjectives(
  team: MatchDetailTeam,
  renderChampionIcon: PlayerDetailViewProps["renderChampionIcon"],
): string {
  const objs: string[] = [];
  if (team.towerKills !== undefined) objs.push(`塔 ${team.towerKills}`);
  if (team.inhibitorKills !== undefined && team.inhibitorKills > 0) objs.push(`水晶 ${team.inhibitorKills}`);
  if (team.dragonKills !== undefined) objs.push(`小龙 ${team.dragonKills}`);
  if (team.baronKills !== undefined) objs.push(`大龙 ${team.baronKills}`);
  if (team.riftHeraldKills !== undefined && team.riftHeraldKills > 0) objs.push(`先锋 ${team.riftHeraldKills}`);
  if (team.hordeKills !== undefined && team.hordeKills > 0) objs.push(`巢虫 ${team.hordeKills}`);

  const firsts: string[] = [];
  if (team.firstBlood) firsts.push("一血");
  if (team.firstTower) firsts.push("一塔");
  if (team.firstDragon) firsts.push("首龙");
  if (team.firstBaron) firsts.push("首大龙");

  const bansHtml = team.bans && team.bans.length
    ? `<div class="md-bans"><span>禁用</span>${team.bans.map((id) => renderChampionIcon(id, `英雄 ${id}`, "var(--surface)", "md-ban-icon")).join("")}</div>`
    : "";

  return `
    <div class="md-team-sub">
      <div class="md-obj-list num">
        ${objs.map((o) => `<span>${o}</span>`).join("")}
        ${firsts.map((f) => `<span class="md-first-tag">${f}</span>`).join("")}
      </div>
      ${bansHtml}
    </div>
  `;
}

function renderOverviewPlayerRow(
  p: MatchParticipant,
  maxDamage: number,
  durationMins: number,
  escape: (v: string) => string,
  renderChampionIcon: PlayerDetailViewProps["renderChampionIcon"],
  renderAssetIcon: PlayerDetailViewProps["renderAssetIcon"],
): string {
  const dmgPct = Math.max(4, Math.round((p.damage / maxDamage) * 100));
  const canOpen = Boolean(p.puuid && p.puuid !== "00000000-0000-0000-0000-000000000000");
  const csPerMin = (p.cs / durationMins).toFixed(1);
  const kdaRatio = p.deaths === 0 ? "完美" : ((p.kills + p.assists) / p.deaths).toFixed(1);
  const levelBadge = p.champLevel ? `<span class="mp-champ-lvl num">${p.champLevel}</span>` : "";

  const badges = [
    p.mvp ? `<span class="mp-badge mp-badge--mvp">MVP</span>` : "",
    p.svp ? `<span class="mp-badge mp-badge--svp">SVP</span>` : "",
    multiKillBadge(p.largestMultiKill),
    p.firstBlood ? `<span class="mp-badge mp-badge--fb">一血</span>` : "",
  ].filter(Boolean).join("");

  const hasAugments = Boolean(p.augments && p.augments.length > 0);
  const runesOrAugs = hasAugments
    ? `<div class="md-runes">${p.augments!.slice(0, 4).map((id) => renderAssetIcon("augment", id, "md-rune-icon")).join("")}</div>`
    : (p.perkPrimaryId || p.perkSubStyle)
      ? `<div class="md-runes">${p.perkPrimaryId ? renderAssetIcon("perk", p.perkPrimaryId, "md-rune-icon") : ""}${p.perkSubStyle ? renderAssetIcon("perk", p.perkSubStyle, "md-rune-icon md-rune-icon--sub") : ""}</div>`
      : "";

  return `<div class="md-player md-player--rich ${p.isSelf ? "is-self" : ""}">
    <div class="md-p-champ">
      <div class="mp-m-avatar">${renderChampionIcon(p.championId, p.championName, "var(--surface)")}${levelBadge}</div>
      <div class="md-spells">
        ${p.spell1Id ? renderAssetIcon("spell", p.spell1Id, "md-spell-icon") : ""}
        ${p.spell2Id ? renderAssetIcon("spell", p.spell2Id, "md-spell-icon") : ""}
      </div>
      ${runesOrAugs}
    </div>
    <div class="md-p-name">
      <div class="md-p-name-top">
        ${canOpen
          ? `<button class="md-player-link" data-open-player-puuid="${escape(p.puuid)}" data-open-player-name="${escape(p.gameName)}">${escape(p.gameName)}</button>`
          : `<span>${escape(p.gameName)}</span>`}
        ${badges}
      </div>
      <small>${escape(p.championName)}${p.role ? ` · ${escape(p.role)}` : ""}${p.score ? ` · 评分 ${p.score}` : ""}</small>
    </div>
    <div class="md-p-kda num">
      <strong>${p.kills}/${p.deaths}/${p.assists}</strong>
      <span>${kdaRatio} · 参团 ${p.killParticipation ?? 0}%</span>
    </div>
    <div class="md-p-dmg">
      <div class="md-dmg-val num"><strong>${formatK(p.damage)}</strong><span>${p.damageShare ?? 0}%</span></div>
      <div class="md-dmg-track"><div class="md-dmg-fill" style="width:${dmgPct}%"></div></div>
    </div>
    <div class="md-p-econ num">
      <strong>${formatK(p.gold)}</strong>
      <span>${p.cs} 刀 (${csPerMin})</span>
    </div>
    <div class="md-p-items">
      ${renderItemSlots(p.items, p.trinket, renderAssetIcon, true)}
    </div>
  </div>`;
}

function renderDetailedStatsTable(
  detail: MatchDetail,
  escape: (v: string) => string,
  renderChampionIcon: PlayerDetailViewProps["renderChampionIcon"],
): string {
  return detail.teams.map((team) => `
    <section class="md-team ${team.win ? "is-win" : "is-loss"}">
      <header class="md-team-head">
        <strong>${team.teamId === 100 ? "蓝色方" : "红色方"} · ${team.win ? "胜利" : "失败"}</strong>
        <span class="num">${team.kills}/${team.deaths}/${team.assists} · 总伤 ${formatK(team.totalDamage)} · 总金 ${formatK(team.totalGold)}</span>
      </header>
      <div class="md-stats-table">
        <div class="md-st-head">
          <span>玩家</span>
          <span>伤害构成 (物/法/真)</span>
          <span>承伤 / 减免</span>
          <span>治疗 / 控制</span>
          <span>推塔 / 战略点</span>
          <span>视野 (插/排/真)</span>
          <span>经济 / 连杀 / 暴击</span>
        </div>
        ${team.players.map((p) => {
          const phys = p.physicalDamage ?? 0;
          const mag = p.magicDamage ?? 0;
          const tru = p.trueDamage ?? 0;
          const total = Math.max(1, phys + mag + tru);
          const physPct = Math.round((phys / total) * 100);
          const magPct = Math.round((mag / total) * 100);
          const truePct = Math.max(0, 100 - physPct - magPct);
          const canOpen = Boolean(p.puuid && p.puuid !== "00000000-0000-0000-0000-000000000000");
          return `<div class="md-st-row ${p.isSelf ? "is-self" : ""}">
            <div class="md-st-player">
              ${renderChampionIcon(p.championId, p.championName, "var(--surface)", "md-st-avatar")}
              <div>
                ${canOpen
                  ? `<button class="md-player-link" data-open-player-puuid="${escape(p.puuid)}" data-open-player-name="${escape(p.gameName)}">${escape(p.gameName)}</button>`
                  : `<span>${escape(p.gameName)}</span>`}
                <small>${escape(p.championName)} · Lv.${p.champLevel ?? 0}</small>
              </div>
            </div>
            <div class="md-st-dmg num">
              <div><strong>${formatK(p.damage)}</strong> <small>${formatK(phys)} / ${formatK(mag)} / ${formatK(tru)}</small></div>
              <div class="mp-dmg-mix-bar" title="物理 ${formatK(phys)} · 魔法 ${formatK(mag)} · 真实 ${formatK(tru)}">
                <span class="is-phys" style="width:${physPct}%"></span>
                <span class="is-mag" style="width:${magPct}%"></span>
                <span class="is-true" style="width:${truePct}%"></span>
              </div>
            </div>
            <div class="md-st-cell num"><strong>${formatK(p.damageTaken)}</strong><small>减免 ${formatK(p.damageMitigated ?? 0)}</small></div>
            <div class="md-st-cell num"><strong>${formatK(p.totalHeal ?? 0)}</strong><small>控制 ${p.ccTime ?? 0}s</small></div>
            <div class="md-st-cell num"><strong>${formatK(p.turretDamage ?? 0)}</strong><small>战略 ${formatK(p.objectiveDamage ?? 0)}</small></div>
            <div class="md-st-cell num"><strong>${p.visionScore} 分</strong><small>${p.wardsPlaced ?? 0} / ${p.wardsKilled ?? 0} / ${p.controlWards ?? 0}</small></div>
            <div class="md-st-cell num"><strong>${formatK(p.gold)}</strong><small>花 ${formatK(p.goldSpent ?? 0)}${p.largestKillingSpree ? ` · ${p.largestKillingSpree}连杀` : ""}${p.largestCrit ? ` · 暴${p.largestCrit}` : ""}</small></div>
          </div>`;
        }).join("")}
      </div>
    </section>
  `).join("");
}

function renderTimelineSvg(timeline: MatchTimeline): string {
  const frames = timeline.frames;
  if (frames.length < 2) {
    return `<div class="empty-state"><span>帧数不足，无法绘制经济走势图</span></div>`;
  }
  const width = 760;
  const height = 210;
  const padL = 46;
  const padR = 16;
  const padT = 18;
  const padB = 28;
  const plotW = width - padL - padR;
  const plotH = height - padT - padB;
  const midY = padT + plotH / 2;

  const maxAbs = Math.max(2000, ...frames.map((f) => Math.abs(f.goldDiff)));
  const maxMin = Math.max(1, frames[frames.length - 1].minute);

  const xOf = (min: number) => padL + (min / maxMin) * plotW;
  const yOf = (diff: number) => midY - (diff / maxAbs) * (plotH / 2 - 4);

  const linePts = frames.map((f) => `${xOf(f.minute).toFixed(1)},${yOf(f.goldDiff).toFixed(1)}`).join(" ");
  const areaPts = `${xOf(frames[0].minute).toFixed(1)},${midY.toFixed(1)} ${linePts} ${xOf(frames[frames.length - 1].minute).toFixed(1)},${midY.toFixed(1)}`;

  const ticks = [0, 0.25, 0.5, 0.75, 1].map((t) => {
    const min = Math.round(maxMin * t);
    return { x: xOf(min), label: `${min}m` };
  });

  const last = frames[frames.length - 1];
  const lastColor = last.goldDiff >= 0 ? "var(--info)" : "var(--negative)";

  return `
    <div class="md-tl-chart-wrap">
      <svg class="md-tl-svg" viewBox="0 0 ${width} ${height}" role="img" aria-label="队伍经济差走势图">
        <defs>
          <clipPath id="clip-blue-${timeline.gameId}"><rect x="${padL}" y="${padT}" width="${plotW}" height="${plotH / 2}" /></clipPath>
          <clipPath id="clip-red-${timeline.gameId}"><rect x="${padL}" y="${midY}" width="${plotW}" height="${plotH / 2}" /></clipPath>
        </defs>
        <line x1="${padL}" y1="${padT}" x2="${width - padR}" y2="${padT}" class="md-tl-grid" />
        <line x1="${padL}" y1="${midY}" x2="${width - padR}" y2="${midY}" class="md-tl-zero" />
        <line x1="${padL}" y1="${padT + plotH}" x2="${width - padR}" y2="${padT + plotH}" class="md-tl-grid" />

        <text x="${padL - 6}" y="${padT + 4}" text-anchor="end" class="md-tl-axis">+${formatK(maxAbs)}</text>
        <text x="${padL - 6}" y="${midY + 4}" text-anchor="end" class="md-tl-axis">0</text>
        <text x="${padL - 6}" y="${padT + plotH + 4}" text-anchor="end" class="md-tl-axis">-${formatK(maxAbs)}</text>

        <polygon points="${areaPts}" class="md-tl-area-blue" clip-path="url(#clip-blue-${timeline.gameId})" />
        <polygon points="${areaPts}" class="md-tl-area-red" clip-path="url(#clip-red-${timeline.gameId})" />
        <polyline points="${linePts}" fill="none" stroke="${lastColor}" stroke-width="2" stroke-linejoin="round" />

        ${ticks.map((t) => `<text x="${t.x.toFixed(1)}" y="${height - 8}" text-anchor="middle" class="md-tl-axis">${t.label}</text>`).join("")}
      </svg>
    </div>
  `;
}

function renderTimelineTab(props: {
  timeline: MatchTimeline | null;
  loading: boolean;
  error: string | null;
  escape: (v: string) => string;
  icon: (name: string, size?: number) => string;
}): string {
  const { timeline, loading, error, escape, icon } = props;
  if (loading && !timeline) {
    return `<div class="loading-panel"><span class="loading-spinner">${icon("loader-circle", 20)}</span><strong>正在读取经济走势与关键事件</strong></div>`;
  }
  if (!timeline) {
    return `<div class="empty-state"><span>${escape(error ?? "该场对局暂无时间轴数据")}</span></div>`;
  }
  const lastFrame = timeline.frames[timeline.frames.length - 1];
  const finalDiff = lastFrame?.goldDiff ?? 0;
  const finalLabel = finalDiff === 0
    ? "持平"
    : `${finalDiff > 0 ? "蓝方领先" : "红方领先"} ${formatK(Math.abs(finalDiff))}`;

  return `
    <section class="md-tl-section">
      <div class="md-tl-summary num">
        <div><span>蓝方最大领先</span><strong class="is-blue">${timeline.peakBlueLead > 0 ? `+${formatK(timeline.peakBlueLead)}` : "—"}</strong></div>
        <div><span>红方最大领先</span><strong class="is-red">${timeline.peakRedLead < 0 ? `+${formatK(Math.abs(timeline.peakRedLead))}` : "—"}</strong></div>
        <div><span>终局经济差</span><strong>${finalLabel}</strong></div>
        <div><span>关键事件</span><strong>${timeline.events.length} 项</strong></div>
      </div>
      ${renderTimelineSvg(timeline)}
      <div class="md-tl-events-wrap">
        <h3>关键事件时间轴</h3>
        ${timeline.events.length ? `<div class="md-tl-events">
          ${timeline.events.map((ev) => `<div class="md-tl-event ${ev.teamId === 100 ? "is-blue" : "is-red"}">
            <span class="md-tl-time num">${formatTimestamp(ev.timestampMs)}</span>
            <span class="md-tl-dot"></span>
            <div class="md-tl-ev-body">
              <strong>${escape(ev.title)}</strong>
              <span>${escape(ev.detail)}</span>
            </div>
          </div>`).join("")}
        </div>` : `<div class="empty-state"><span>未记录到史诗野怪或推进关键事件</span></div>`}
      </div>
    </section>
  `;
}

export function renderMatchDetailDrawer(props: {
  open: boolean;
  loading: boolean;
  error: string | null;
  detail: MatchDetail | null;
  activeTab: MatchDetailTab;
  timeline: MatchTimeline | null;
  timelineLoading: boolean;
  timelineError: string | null;
  assetMaps: GameAssetMaps;
  escape: (value: string) => string;
  icon: (name: string, size?: number) => string;
  renderChampionIcon: PlayerDetailViewProps["renderChampionIcon"];
  renderAssetIcon: PlayerDetailViewProps["renderAssetIcon"];
}): string {
  if (!props.open) return "";
  const {
    loading,
    error,
    detail,
    activeTab,
    timeline,
    timelineLoading,
    timelineError,
    escape,
    icon,
    renderChampionIcon,
    renderAssetIcon,
  } = props;
  const maxDamage = detail
    ? Math.max(1, ...detail.teams.flatMap((t) => t.players.map((p) => p.damage)))
    : 1;
  const durationMins = detail ? Math.max(1, detail.durationSeconds / 60) : 1;

  let body = "";
  if (loading && !detail) {
    body = `<div class="loading-panel"><span class="loading-spinner">${icon("loader-circle", 22)}</span><strong>正在读取 10 人对局详情</strong></div>`;
  } else if (!detail) {
    body = `<div class="loading-panel"><strong>无法读取对局详情</strong><span>${escape(error ?? "")}</span></div>`;
  } else {
    const endTag = detail.endedInEarlySurrender
      ? `<span class="md-meta-pill">提前重开</span>`
      : detail.endedInSurrender
        ? `<span class="md-meta-pill">投降结束</span>`
        : "";
    const metaBar = `<div class="md-top-bar">
      <div class="md-meta num">
        <span>${escape(detail.mode)}</span>
        ${detail.gameVersion ? `<span>v${escape(detail.gameVersion)}</span>` : ""}
        <span>时长 ${formatDuration(detail.durationSeconds)}</span>
        <span>${formatDate(detail.playedAtMs)}</span>
        ${endTag}
        <button class="text-button md-copy-id" data-copy-game-id="${detail.gameId}" title="复制对局 ID">#${detail.gameId}</button>
      </div>
      <div class="mp-seg" role="tablist" aria-label="对局详情分页">
        <button class="${activeTab === "overview" ? "is-active" : ""}" data-match-detail-tab="overview">战绩总览</button>
        <button class="${activeTab === "stats" ? "is-active" : ""}" data-match-detail-tab="stats">详细数据</button>
        <button class="${activeTab === "timeline" ? "is-active" : ""}" data-match-detail-tab="timeline">经济与时间轴</button>
      </div>
    </div>`;

    let tabBody = "";
    if (activeTab === "overview") {
      tabBody = detail.teams.map((team) => `<section class="md-team ${team.win ? "is-win" : "is-loss"}">
        <header class="md-team-head">
          <strong>${team.teamId === 100 ? "蓝色方" : "红色方"} · ${team.win ? "胜利" : "失败"}</strong>
          <span class="num">${team.kills} / ${team.deaths} / ${team.assists} · 总伤 ${formatK(team.totalDamage)} · 总金 ${formatK(team.totalGold)}</span>
        </header>
        ${renderTeamObjectives(team, renderChampionIcon)}
        <div class="md-players">
          ${team.players.map((p) => renderOverviewPlayerRow(p, maxDamage, durationMins, escape, renderChampionIcon, renderAssetIcon)).join("")}
        </div>
      </section>`).join("");
    } else if (activeTab === "stats") {
      tabBody = renderDetailedStatsTable(detail, escape, renderChampionIcon);
    } else {
      tabBody = renderTimelineTab({
        timeline,
        loading: timelineLoading,
        error: timelineError,
        escape,
        icon,
      });
    }
    body = `${metaBar}${tabBody}`;
  }

  return `<div class="detail-backdrop" data-action="close-match-detail">
    <aside class="detail-drawer match-detail-drawer match-detail-drawer--wide" role="dialog" aria-modal="true" aria-label="对局详情">
      <header>
        <div><h2>对局详情</h2></div>
        <button class="icon-button" data-action="close-match-detail" aria-label="关闭详情">${icon("x", 17)}</button>
      </header>
      <div class="md-body">${body}</div>
    </aside>
  </div>`;
}

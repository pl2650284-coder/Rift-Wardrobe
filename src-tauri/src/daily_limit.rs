use crate::{
    discovery,
    lcu::LcuClient,
    match_history::{extract_history_games, is_valid_puuid, number, text},
    models::now_ms,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

const MAX_LOGS: usize = 50;
const MAX_GAMES_LIMIT: u32 = 99;
const SYNC_INTERVAL_SECS: u64 = 30;
const PHASE_SYNC_MIN_GAP_SECS: u64 = 3;
const ENFORCE_SYNC_MIN_GAP_SECS: u64 = 2;
const FAILED_SYNC_RETRY_SECS: u64 = 3;
const KILL_COOLDOWN_SECS: u64 = 2;
const HISTORY_PAGE_SIZE: usize = 20;
const MAX_HISTORY_PAGES: usize = 5;
const CURRENT_SUMMONER_ENDPOINT: &str = "/lol-summoner/v1/current-summoner";
pub const GUARD_CLI_ARG: &str = "--daily-limit-guard";
const GUARD_TASK_NAME: &str = "XiayinDailyLimitGuard";
const MAIN_APP_MUTEX_NAME: &str = "Local\\XiayinLolAssistantMainInstance";
const GUARD_MUTEX_NAME: &str = "Local\\XiayinDailyLimitGuardInstance";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalDay {
    pub date: String,
    pub start_ms: u64,
    pub end_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DailyLimitPlan {
    pub date: String,
    pub max_games: u32,
    pub locked_at_ms: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DailyLimitData {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub plans: BTreeMap<String, DailyLimitPlan>,
    #[serde(default)]
    pub blocked_date: Option<String>,
}

impl DailyLimitData {
    pub fn prune_expired(&mut self, today: &str) -> bool {
        let before_plans = self.plans.len();
        let before_blocked = self.blocked_date.clone();
        self.plans.retain(|date, _| date.as_str() >= today);
        if self.blocked_date.as_deref() != Some(today)
            || !self.plans.contains_key(today)
        {
            self.blocked_date = None;
        }
        self.plans.len() != before_plans || self.blocked_date != before_blocked
    }

    pub fn has_active_or_future_plans(&self, today: &str) -> bool {
        self.plans.keys().any(|date| date.as_str() >= today)
    }

    pub fn is_today_blocked(&self, today: &str) -> bool {
        if !self.enabled {
            return false;
        }
        self.plans.get(today).is_some_and(|plan| {
            plan.max_games == 0 || self.blocked_date.as_deref() == Some(today)
        })
    }

    pub fn sanitize(&mut self, today: &str) -> bool {
        let before_len = self.plans.len();
        let before_blocked = self.blocked_date.clone();
        self.plans.retain(|date, plan| {
            parse_date_ymd(date).is_some()
                && date.as_str() >= today
                && plan.date == *date
                && plan.max_games <= MAX_GAMES_LIMIT
        });
        if self.blocked_date.as_deref() != Some(today)
            || !self.plans.contains_key(today)
        {
            self.blocked_date = None;
        }
        self.plans.len() != before_len || self.blocked_date != before_blocked
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyLimitLog {
    pub id: String,
    pub timestamp_ms: u64,
    pub action: String,
    pub detail: String,
    pub status: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyLimitSnapshot {
    pub enabled: bool,
    pub today: String,
    pub today_plan: Option<DailyLimitPlan>,
    pub plans: Vec<DailyLimitPlan>,
    pub can_disable: bool,
    pub can_exit_app: bool,
    pub guard_active: bool,
    pub played_today: u32,
    pub in_active_game: bool,
    pub limit_reached: bool,
    pub exceeded: bool,
    pub data_synced: bool,
    pub summoner_name: Option<String>,
    pub last_sync_ms: Option<u64>,
    pub last_kill_ms: Option<u64>,
    pub revision: u64,
    pub logs: Vec<DailyLimitLog>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyLimitTriggeredEvent {
    pub date: String,
    pub played_today: u32,
    pub max_games: u32,
    pub reason: String,
}

#[derive(Default)]
pub struct DailyLimit {
    data: DailyLimitData,
    path: Option<PathBuf>,
    revision: u64,
    logs: Vec<DailyLimitLog>,

    tracked_date: String,
    tracked_puuid: String,
    summoner_name: Option<String>,
    history_game_ids_today: HashSet<u64>,
    recently_finished_today: HashSet<u64>,
    active_game_id: Option<u64>,
    last_phase: String,
    data_synced: bool,
    last_sync_at: Option<Instant>,
    last_sync_attempt_at: Option<Instant>,
    last_sync_ms: Option<u64>,
    last_kill_at: Option<Instant>,
    last_kill_ms: Option<u64>,
}

impl DailyLimit {
    pub fn load(path: PathBuf) -> Self {
        let day = current_local_day();
        let mut engine = Self {
            path: Some(path.clone()),
            tracked_date: day.date.clone(),
            ..Self::default()
        };
        if let Ok(bytes) = fs::read(&path) {
            if let Ok(mut parsed) = serde_json::from_slice::<DailyLimitData>(&bytes) {
                let pruned = parsed.sanitize(&day.date);
                engine.data = parsed;
                if pruned {
                    let _ = engine.save();
                }
            }
        }
        engine.sync_background_guard(&day.date);
        engine
    }

    fn sync_background_guard(&self, today: &str) {
        #[cfg(not(test))]
        {
            let Some(path) = &self.path else {
                return;
            };
            let need_guard = self.data.enabled && self.data.has_active_or_future_plans(today);
            let has_today_plan = self.data.enabled && self.data.plans.contains_key(today);
            let config_path = path.clone();
            std::thread::spawn(move || {
                if need_guard {
                    let _ = install_guard_scheduled_task(&config_path);
                    if has_today_plan {
                        ensure_headless_guard_running(&config_path);
                    }
                } else {
                    remove_guard_scheduled_task();
                }
            });
        }
        #[cfg(test)]
        {
            let _ = today;
        }
    }

    fn save(&self) -> Result<(), String> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let parent = path.parent().ok_or("每日限局配置目录无效")?;
        fs::create_dir_all(parent).map_err(|_| "无法创建每日限局配置目录")?;
        let bytes =
            serde_json::to_vec_pretty(&self.data).map_err(|_| "无法序列化每日限局配置")?;
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, bytes).map_err(|_| "无法写入每日限局配置")?;
        fs::rename(&tmp, path).map_err(|_| "无法保存每日限局配置")?;
        Ok(())
    }

    fn ensure_current_day(&mut self, day: &LocalDay) -> bool {
        let mut changed = false;
        if self.tracked_date != day.date {
            self.tracked_date = day.date.clone();
            self.history_game_ids_today.clear();
            self.recently_finished_today.clear();
            self.active_game_id = None;
            self.data_synced = false;
            self.last_sync_at = None;
            self.last_sync_attempt_at = None;
            self.last_sync_ms = None;
            changed = true;
        }
        if self.data.prune_expired(&day.date) {
            let _ = self.save();
            self.sync_background_guard(&day.date);
            self.log("日程更新", "已清理过期日期的限局计划", "success");
            changed = true;
        }
        if changed {
            self.revision += 1;
        }
        changed
    }

    fn played_today_count(&self) -> u32 {
        self.history_game_ids_today
            .union(&self.recently_finished_today)
            .count() as u32
    }

    fn log(&mut self, action: &str, detail: &str, status: &str) {
        self.revision += 1;
        let ts = now_ms();
        self.logs.insert(
            0,
            DailyLimitLog {
                id: format!("daily-limit-{ts}-{}", self.revision),
                timestamp_ms: ts,
                action: action.to_string(),
                detail: detail.to_string(),
                status: status.to_string(),
            },
        );
        self.logs.truncate(MAX_LOGS);
    }

    pub fn snapshot(&mut self) -> DailyLimitSnapshot {
        let day = current_local_day();
        self.ensure_current_day(&day);
        self.snapshot_for_day(&day.date)
    }

    fn snapshot_for_day(&self, today: &str) -> DailyLimitSnapshot {
        let today_plan = self.data.plans.get(today).cloned();
        let plans: Vec<DailyLimitPlan> = self
            .data
            .plans
            .values()
            .filter(|plan| plan.date.as_str() >= today)
            .cloned()
            .collect();
        let played_today = self.played_today_count();
        let in_active_game = is_in_game_phase(&self.last_phase);
        let today_blocked = self.data.is_today_blocked(today);
        let limit_reached = today_plan.as_ref().is_some_and(|plan| {
            today_blocked || (self.data_synced && played_today >= plan.max_games)
        });
        let exceeded = self.data.enabled
            && today_plan.as_ref().is_some_and(|plan| {
                if self.data_synced {
                    is_limit_exceeded(played_today, plan.max_games, &self.last_phase)
                } else {
                    today_blocked
                        && !self.last_phase.is_empty()
                        && (plan.max_games == 0 || !is_end_of_game_phase(&self.last_phase))
                }
            });
        let can_disable = !self.data.enabled || !self.data.has_active_or_future_plans(today);
        let can_exit_app = !(self.data.enabled && today_plan.is_some());
        let guard_active = self.data.enabled && self.data.has_active_or_future_plans(today);

        DailyLimitSnapshot {
            enabled: self.data.enabled,
            today: today.to_string(),
            today_plan,
            plans,
            can_disable,
            can_exit_app,
            guard_active,
            played_today,
            in_active_game,
            limit_reached,
            exceeded,
            data_synced: self.data_synced,
            summoner_name: self.summoner_name.clone(),
            last_sync_ms: self.last_sync_ms,
            last_kill_ms: self.last_kill_ms,
            revision: self.revision,
            logs: self.logs.clone(),
        }
    }

    pub fn is_quota_blocking(&mut self) -> bool {
        let day = current_local_day();
        self.ensure_current_day(&day);
        if !self.data.enabled {
            return false;
        }
        let Some(plan) = self.data.plans.get(&day.date) else {
            return false;
        };
        if self.data.is_today_blocked(&day.date) {
            return true;
        }
        self.data_synced && self.played_today_count() >= plan.max_games
    }

    pub fn can_exit_app(&mut self) -> bool {
        let day = current_local_day();
        self.ensure_current_day(&day);
        !(self.data.enabled && self.data.plans.contains_key(&day.date))
    }

    pub fn on_disconnect(&mut self) -> bool {
        let changed = self.data_synced || !self.last_phase.is_empty() || self.active_game_id.is_some();
        self.last_phase.clear();
        self.active_game_id = None;
        self.data_synced = false;
        self.last_sync_at = None;
        self.last_sync_attempt_at = None;
        if changed {
            self.revision += 1;
        }
        changed
    }

    pub fn set_enabled(&mut self, enabled: bool) -> Result<DailyLimitSnapshot, String> {
        let day = current_local_day();
        self.set_enabled_on_date(enabled, &day)
    }

    pub(crate) fn set_enabled_on_date(
        &mut self,
        enabled: bool,
        day: &LocalDay,
    ) -> Result<DailyLimitSnapshot, String> {
        self.ensure_current_day(day);
        if self.data.enabled == enabled {
            return Ok(self.snapshot_for_day(&day.date));
        }
        if !enabled && self.data.has_active_or_future_plans(&day.date) {
            return Err("存在已锁定的限局计划，在计划日期结束前不可关闭该功能".to_string());
        }
        self.data.enabled = enabled;
        self.save()?;
        self.sync_background_guard(&day.date);
        self.log(
            if enabled { "开启限局保护" } else { "关闭限局保护" },
            if enabled {
                "已开启每日对局上限保护"
            } else {
                "已关闭每日对局上限保护"
            },
            "success",
        );
        Ok(self.snapshot_for_day(&day.date))
    }

    pub fn set_plan(&mut self, date: String, max_games: u32) -> Result<DailyLimitSnapshot, String> {
        let day = current_local_day();
        self.set_plan_on_date(date, max_games, &day)
    }

    pub(crate) fn set_plan_on_date(
        &mut self,
        date: String,
        max_games: u32,
        day: &LocalDay,
    ) -> Result<DailyLimitSnapshot, String> {
        self.ensure_current_day(day);
        let normalized_date = date.trim().to_string();
        if parse_date_ymd(&normalized_date).is_none() {
            return Err("日期格式无效，请选择有效日期 (YYYY-MM-DD)".to_string());
        }
        if normalized_date.as_str() < day.date.as_str() {
            return Err("只能为今天或之后的日期设置限局计划".to_string());
        }
        if max_games > MAX_GAMES_LIMIT {
            return Err(format!("每日上限需在 0–{MAX_GAMES_LIMIT} 把之间"));
        }
        if !self.data.enabled {
            return Err("请先开启每日限局保护开关后再设置计划".to_string());
        }
        if self.data.plans.contains_key(&normalized_date) {
            return Err(format!(
                "{normalized_date} 的计划已锁定，当天结束前不可修改"
            ));
        }

        let plan = DailyLimitPlan {
            date: normalized_date.clone(),
            max_games,
            locked_at_ms: now_ms(),
        };
        self.data.plans.insert(normalized_date.clone(), plan);
        if normalized_date == day.date
            && (max_games == 0 || (self.data_synced && self.played_today_count() >= max_games))
        {
            self.data.blocked_date = Some(day.date.clone());
        }
        self.save()?;
        self.sync_background_guard(&day.date);
        self.log(
            "锁定限局计划",
            &format!(
                "已锁定 {normalized_date} 最多玩 {max_games} 把（当天结束前不可修改）"
            ),
            "success",
        );
        Ok(self.snapshot_for_day(&day.date))
    }

    pub async fn refresh_from_client(
        &mut self,
        client: &LcuClient,
    ) -> Result<DailyLimitSnapshot, String> {
        let day = current_local_day();
        self.ensure_current_day(&day);
        self.sync_from_lcu(client, &day).await?;
        Ok(self.snapshot_for_day(&day.date))
    }

    async fn sync_from_lcu(&mut self, client: &LcuClient, day: &LocalDay) -> Result<(), String> {
        self.last_sync_attempt_at = Some(Instant::now());
        let summoner = client
            .profile_json(CURRENT_SUMMONER_ENDPOINT)
            .await
            .map_err(|_| "无法读取当前召唤师信息".to_string())?;
        let puuid = text(&summoner, "puuid")
            .filter(|value| is_valid_puuid(value))
            .ok_or_else(|| "无法识别当前登录账号".to_string())?
            .to_string();
        let display_name = text(&summoner, "gameName")
            .or_else(|| text(&summoner, "displayName"))
            .map(str::to_string);

        if self.tracked_puuid != puuid {
            self.tracked_puuid = puuid.clone();
            self.history_game_ids_today.clear();
            self.recently_finished_today.clear();
            self.active_game_id = None;
        }
        self.summoner_name = display_name;

        let mut collected = HashSet::new();
        for page in 0..MAX_HISTORY_PAGES {
            let beg = page * HISTORY_PAGE_SIZE;
            let end = beg + HISTORY_PAGE_SIZE - 1;
            let primary_endpoint = format!(
                "/lol-match-history/v1/products/lol/{puuid}/matches?begIndex={beg}&endIndex={end}"
            );
            let history = match client.profile_json(&primary_endpoint).await {
                Ok(val) => val,
                Err(_) if page == 0 => {
                    let fallback_endpoint = format!(
                        "/lol-match-history/v1/products/lol/current-summoner/matches?begIndex={beg}&endIndex={end}"
                    );
                    client
                        .profile_json(&fallback_endpoint)
                        .await
                        .map_err(|_| "无法读取客户端对局记录".to_string())?
                }
                Err(_) => break,
            };
            let games = extract_history_games(&history);
            let (ids, may_have_more) =
                extract_today_game_ids(games, &puuid, day.start_ms, day.end_ms);
            for id in ids {
                collected.insert(id);
            }
            if !may_have_more {
                break;
            }
        }

        let prev_count = self.played_today_count();
        self.history_game_ids_today = collected;
        // Once LCU history has recorded a recently finished game, deduplicate cleanly.
        self.recently_finished_today
            .retain(|gid| !self.history_game_ids_today.contains(gid));
        self.data_synced = true;
        self.last_sync_at = Some(Instant::now());
        self.last_sync_ms = Some(now_ms());
        let next_count = self.played_today_count();
        if prev_count != next_count {
            self.revision += 1;
        }
        Ok(())
    }

    pub async fn tick(
        &mut self,
        client: &LcuClient,
        phase: &str,
    ) -> (bool, Option<DailyLimitTriggeredEvent>) {
        let day = current_local_day();
        let day_changed = self.ensure_current_day(&day);
        let prev_rev = self.revision;
        let prev_phase = self.last_phase.clone();
        let phase_changed = prev_phase != phase;
        self.last_phase = phase.to_string();

        if !self.data.enabled {
            if matches!(phase, "None" | "Lobby" | "Matchmaking") {
                self.active_game_id = None;
            }
            return (day_changed || self.revision != prev_rev, None);
        }

        if is_in_game_phase(phase) {
            if self.active_game_id.is_none() {
                if let Ok(Some(session)) = client.get_gameflow_session().await {
                    if let Some(gid) = extract_session_game_id(&session) {
                        self.active_game_id = Some(gid);
                    }
                }
            }
        } else if is_end_of_game_phase(phase) {
            if let Some(gid) = self.active_game_id.take() {
                if self.recently_finished_today.insert(gid) {
                    self.revision += 1;
                }
            } else if phase_changed {
                if let Ok(Some(session)) = client.get_gameflow_session().await {
                    if let Some(gid) = extract_session_game_id(&session) {
                        if self.recently_finished_today.insert(gid) {
                            self.revision += 1;
                        }
                    }
                }
            }
        } else if matches!(phase, "None" | "Lobby" | "Matchmaking") {
            self.active_game_id = None;
        }

        let has_today_plan = self.data.enabled && self.data.plans.contains_key(&day.date);
        let in_urgent_pregame = matches!(phase, "ReadyCheck" | "ChampSelect");
        let entering_play = phase_changed && is_attempting_game_phase(phase);
        let entering_end = phase_changed && is_end_of_game_phase(phase);
        let unsynced_retry_due = !self.data_synced
            && self
                .last_sync_attempt_at
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(FAILED_SYNC_RETRY_SECS));
        let sync_due = if !has_today_plan && in_urgent_pregame {
            false
        } else {
            unsynced_retry_due
                || (has_today_plan
                    && entering_play
                    && self
                        .last_sync_at
                        .is_none_or(|t| t.elapsed() >= Duration::from_secs(ENFORCE_SYNC_MIN_GAP_SECS)))
                || (entering_end
                    && self
                        .last_sync_at
                        .is_none_or(|t| t.elapsed() >= Duration::from_secs(PHASE_SYNC_MIN_GAP_SECS)))
                || (phase_changed
                    && matches!(phase, "Lobby" | "None")
                    && self
                        .last_sync_at
                        .is_none_or(|t| t.elapsed() >= Duration::from_secs(PHASE_SYNC_MIN_GAP_SECS)))
                || self
                    .last_sync_at
                    .is_none_or(|t| t.elapsed() >= Duration::from_secs(SYNC_INTERVAL_SECS))
        };

        if sync_due {
            let _ = self.sync_from_lcu(client, &day).await;
        }

        let mut triggered = None;
        if self.data.enabled {
            if let Some(plan) = self.data.plans.get(&day.date).cloned() {
                let played = self.played_today_count();
                if self.data_synced
                    && played >= plan.max_games
                    && self.data.blocked_date.as_deref() != Some(day.date.as_str())
                {
                    self.data.blocked_date = Some(day.date.clone());
                    let _ = self.save();
                }

                let effective_played = if self.data_synced {
                    played
                } else if self.data.is_today_blocked(&day.date) {
                    plan.max_games
                } else {
                    0
                };
                let should_enforce = (self.data_synced || self.data.is_today_blocked(&day.date))
                    && is_limit_exceeded(effective_played, plan.max_games, phase);

                if should_enforce {
                    // Always abort matchmaking / ready check immediately even during kill cooldown.
                    if phase == "ReadyCheck" {
                        let _ = client.decline_ready_check().await;
                    }
                    if matches!(phase, "Matchmaking" | "ReadyCheck") {
                        let _ = client.cancel_matchmaking().await;
                    }

                    let can_kill = self
                        .last_kill_at
                        .is_none_or(|t| t.elapsed() >= Duration::from_secs(KILL_COOLDOWN_SECS));
                    if can_kill {
                        self.last_kill_at = Some(Instant::now());
                        self.last_kill_ms = Some(now_ms());

                        let (lcu_ok, os_outcome) = force_stop_client_and_game(client).await;
                        let terminated = lcu_ok || os_outcome.killed_any;
                        let reason = if !terminated && os_outcome.access_denied {
                            format!(
                                "今日已完成 {effective_played} 把（上限 {} 把），已取消匹配，但无权限结束管理员运行的客户端进程，请以管理员身份运行助手",
                                plan.max_games
                            )
                        } else if effective_played > plan.max_games {
                            format!(
                                "今日已完成 {effective_played} 把，已超出上限 {} 把，已直接终止英雄联盟游戏进程",
                                plan.max_games
                            )
                        } else if plan.max_games == 0 {
                            "今日计划上限为 0 把（当日禁玩），已直接终止英雄联盟游戏进程".to_string()
                        } else {
                            format!(
                                "今日已完成 {effective_played} 把，已达到上限 {} 把，已直接终止英雄联盟游戏进程",
                                plan.max_games
                            )
                        };
                        self.log("超限终止游戏", &reason, "error");
                        show_kill_alert_popup(&day.date, &reason);
                        triggered = Some(DailyLimitTriggeredEvent {
                            date: day.date,
                            played_today: effective_played,
                            max_games: plan.max_games,
                            reason,
                        });
                    }
                }
            }
        }

        (day_changed || self.revision != prev_rev, triggered)
    }
}

pub(crate) fn is_attempting_game_phase(phase: &str) -> bool {
    matches!(
        phase,
        "Matchmaking" | "ReadyCheck" | "ChampSelect" | "GameStart" | "InProgress" | "Reconnect"
    )
}

pub(crate) fn is_in_game_phase(phase: &str) -> bool {
    matches!(phase, "GameStart" | "InProgress" | "Reconnect")
}

pub(crate) fn is_end_of_game_phase(phase: &str) -> bool {
    matches!(phase, "WaitingForStats" | "PreEndOfGame" | "EndOfGame")
}

/// Determines whether today's game limit requires terminating the game/client now.
/// - Strictly over limit (`played_today > max_games`) or zero-game ban (`max_games == 0`):
///   terminate immediately in ANY phase.
/// - Reached limit (`played_today == max_games`, `max_games > 0`):
///   allow staying on the immediate post-game scoreboard (`WaitingForStats` / `PreEndOfGame` / `EndOfGame`)
///   of the final allowed game; in every other phase (`None`, `Lobby`, `Matchmaking`, `ReadyCheck`,
///   `ChampSelect`, `GameStart`, `InProgress`, `Reconnect`, etc.), terminate immediately.
pub(crate) fn is_limit_exceeded(played_today: u32, max_games: u32, phase: &str) -> bool {
    if played_today > max_games {
        return true;
    }
    if played_today < max_games {
        return false;
    }
    if max_games == 0 {
        return true;
    }
    !is_end_of_game_phase(phase)
}

pub(crate) fn extract_session_game_id(session: &Value) -> Option<u64> {
    let game_mode = session
        .pointer("/gameData/queue/gameMode")
        .or_else(|| session.pointer("/map/gameMode"))
        .and_then(Value::as_str);
    if matches!(game_mode, Some("PRACTICETOOL")) {
        return None;
    }
    session
        .pointer("/gameData/gameId")
        .and_then(|v| {
            v.as_u64()
                .or_else(|| v.as_i64().and_then(|n| u64::try_from(n).ok()))
        })
        .filter(|id| *id > 0)
}

pub(crate) fn extract_today_game_ids(
    games: &[Value],
    self_puuid: &str,
    day_start_ms: u64,
    day_end_ms: u64,
) -> (Vec<u64>, bool) {
    let mut ids = Vec::new();
    let mut seen = HashSet::new();
    let mut oldest_ms = u64::MAX;

    for game in games {
        let Some(game_id) = number(game, "gameId").filter(|id| *id > 0) else {
            continue;
        };
        let Some(played_at_ms) = number(game, "gameCreation").filter(|ts| *ts > 0) else {
            continue;
        };
        oldest_ms = oldest_ms.min(played_at_ms);

        if played_at_ms < day_start_ms || played_at_ms >= day_end_ms {
            continue;
        }
        let duration = number(game, "gameDuration").unwrap_or_default();
        if duration == 0 {
            continue;
        }
        if matches!(text(game, "gameMode"), Some("PRACTICETOOL")) {
            continue;
        }
        if is_remake_game(game, self_puuid, duration) {
            continue;
        }
        if seen.insert(game_id) {
            ids.push(game_id);
        }
    }

    let may_have_more =
        games.len() >= HISTORY_PAGE_SIZE && oldest_ms != u64::MAX && oldest_ms >= day_start_ms;
    (ids, may_have_more)
}

fn is_remake_game(game: &Value, self_puuid: &str, duration: u64) -> bool {
    if duration >= 300 {
        return false;
    }
    let Some(participants) = game.get("participants").and_then(Value::as_array) else {
        return false;
    };
    let participant = game
        .get("participantIdentities")
        .and_then(Value::as_array)
        .and_then(|identities| {
            identities
                .iter()
                .find(|ident| {
                    ident
                        .get("player")
                        .and_then(|player| text(player, "puuid"))
                        .is_some_and(|p| p == self_puuid)
                })
                .and_then(|ident| number(ident, "participantId"))
        })
        .and_then(|pid| {
            participants
                .iter()
                .find(|p| number(p, "participantId") == Some(pid))
        })
        .or_else(|| participants.first());

    participant
        .and_then(|p| p.get("stats"))
        .and_then(|stats| stats.get("gameEndedInEarlySurrender"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

#[derive(Default, Debug, Clone, Copy)]
struct TerminateOutcome {
    killed_any: bool,
    access_denied: bool,
}

#[cfg(windows)]
fn terminate_league_processes(client_pid: Option<u32>) -> TerminateOutcome {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let image_targets = [
        ("League of Legends.exe", false),
        ("LeagueClient.exe", true),
        ("LeagueClientUx.exe", true),
        ("LeagueClientUxRender.exe", true),
    ];

    let mut outcome = TerminateOutcome::default();

    for (image, tree) in image_targets {
        let mut cmd = Command::new("taskkill");
        cmd.arg("/F");
        if tree {
            cmd.arg("/T");
        }
        cmd.arg("/IM").arg(image).creation_flags(CREATE_NO_WINDOW);
        if let Ok(output) = cmd.output() {
            if output.status.success() {
                outcome.killed_any = true;
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr);
                let stdout = String::from_utf8_lossy(&output.stdout);
                if stderr.contains("拒绝访问")
                    || stdout.contains("拒绝访问")
                    || stderr.to_ascii_lowercase().contains("access is denied")
                    || stdout.to_ascii_lowercase().contains("access is denied")
                {
                    outcome.access_denied = true;
                }
            }
        }
    }

    if let Some(pid) = client_pid.filter(|pid| *pid > 0) {
        let mut cmd = Command::new("taskkill");
        cmd.args(["/F", "/T", "/PID", &pid.to_string()])
            .creation_flags(CREATE_NO_WINDOW);
        if let Ok(output) = cmd.output() {
            if output.status.success() {
                outcome.killed_any = true;
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr);
                let stdout = String::from_utf8_lossy(&output.stdout);
                if stderr.contains("拒绝访问")
                    || stdout.contains("拒绝访问")
                    || stderr.to_ascii_lowercase().contains("access is denied")
                    || stdout.to_ascii_lowercase().contains("access is denied")
                {
                    outcome.access_denied = true;
                }
            }
        }
    }

    outcome
}

#[cfg(not(windows))]
fn terminate_league_processes(_client_pid: Option<u32>) -> TerminateOutcome {
    TerminateOutcome::default()
}

async fn force_stop_client_and_game(client: &LcuClient) -> (bool, TerminateOutcome) {
    // Layer 1: LCU-side cancel queue, decline ready check, leave lobby, and self-quit
    // (works even when LoL / WeGame runs elevated as Administrator).
    let _ = client.decline_ready_check().await;
    let _ = client.cancel_matchmaking().await;
    let _ = client.leave_lobby().await;
    let lcu_quit_ok = client.quit_client().await.is_ok();
    let lcu_ux_ok = if !lcu_quit_ok {
        client.kill_ux().await.is_ok()
    } else {
        false
    };

    // Layer 2: OS-level force-kill for League of Legends.exe and client processes.
    let pid = client.credentials().process_id;
    let os_outcome = tokio::task::spawn_blocking(move || terminate_league_processes(pid))
        .await
        .unwrap_or_default();

    (lcu_quit_ok || lcu_ux_ok, os_outcome)
}

static ALERT_POPUP_OPEN: AtomicBool = AtomicBool::new(false);

pub(crate) fn format_kill_alert_body(date: &str, reason: &str) -> String {
    format!(
        "{reason}\n\n在今天（{date}）结束前将持续拦截英雄联盟运行，请合理安排休息时间。"
    )
}

#[cfg(all(windows, not(test)))]
fn show_kill_alert_popup(date: &str, reason: &str) {
    use std::sync::atomic::Ordering;
    use windows::{
        core::PCWSTR,
        Win32::UI::WindowsAndMessaging::{
            MessageBoxW, MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MB_TOPMOST,
        },
    };

    if ALERT_POPUP_OPEN
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }

    let title_w = to_wide_null("峡印 · 每日限局提醒");
    let body_w = to_wide_null(&format_kill_alert_body(date, reason));
    std::thread::spawn(move || {
        unsafe {
            let _ = MessageBoxW(
                None,
                PCWSTR(body_w.as_ptr()),
                PCWSTR(title_w.as_ptr()),
                MB_OK | MB_ICONWARNING | MB_TOPMOST | MB_SETFOREGROUND,
            );
        }
        ALERT_POPUP_OPEN.store(false, Ordering::Release);
    });
}

#[cfg(any(not(windows), test))]
fn show_kill_alert_popup(_date: &str, _reason: &str) {
    let _ = &ALERT_POPUP_OPEN;
}

#[cfg(windows)]
pub struct InstanceMutex {
    handle: *mut std::ffi::c_void,
}

#[cfg(windows)]
unsafe impl Send for InstanceMutex {}

#[cfg(windows)]
impl Drop for InstanceMutex {
    fn drop(&mut self) {
        extern "system" {
            fn CloseHandle(h_object: *mut std::ffi::c_void) -> i32;
        }
        if !self.handle.is_null() {
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }
}

#[cfg(not(windows))]
pub struct InstanceMutex;

#[cfg(windows)]
fn to_wide_null(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn acquire_named_mutex(name: &str) -> Option<InstanceMutex> {
    extern "system" {
        fn CreateMutexW(
            lp_mutex_attributes: *const std::ffi::c_void,
            b_initial_owner: i32,
            lp_name: *const u16,
        ) -> *mut std::ffi::c_void;
        fn GetLastError() -> u32;
        fn CloseHandle(h_object: *mut std::ffi::c_void) -> i32;
    }

    const ERROR_ALREADY_EXISTS: u32 = 183;
    let wide = to_wide_null(name);
    let handle = unsafe { CreateMutexW(std::ptr::null(), 0, wide.as_ptr()) };
    if handle.is_null() {
        return None;
    }
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe {
            CloseHandle(handle);
        }
        return None;
    }
    Some(InstanceMutex { handle })
}

#[cfg(not(windows))]
fn acquire_named_mutex(_name: &str) -> Option<InstanceMutex> {
    Some(InstanceMutex)
}

#[cfg(windows)]
fn is_named_mutex_alive(name: &str) -> bool {
    extern "system" {
        fn OpenMutexW(
            dw_desired_access: u32,
            b_inherit_handle: i32,
            lp_name: *const u16,
        ) -> *mut std::ffi::c_void;
        fn CloseHandle(h_object: *mut std::ffi::c_void) -> i32;
    }

    const SYNCHRONIZE: u32 = 0x0010_0000;
    let wide = to_wide_null(name);
    let handle = unsafe { OpenMutexW(SYNCHRONIZE, 0, wide.as_ptr()) };
    if handle.is_null() {
        return false;
    }
    unsafe {
        CloseHandle(handle);
    }
    true
}

#[cfg(not(windows))]
fn is_named_mutex_alive(_name: &str) -> bool {
    false
}

pub fn acquire_main_app_mutex() -> Option<InstanceMutex> {
    acquire_named_mutex(MAIN_APP_MUTEX_NAME)
}

fn is_main_app_running() -> bool {
    is_named_mutex_alive(MAIN_APP_MUTEX_NAME)
}

#[cfg(windows)]
pub(crate) fn is_any_league_process_running() -> bool {
    #[repr(C)]
    struct ProcessEntry32W {
        dw_size: u32,
        cnt_usage: u32,
        th32_process_id: u32,
        th32_default_heap_id: usize,
        th32_module_id: u32,
        cnt_threads: u32,
        th32_parent_process_id: u32,
        pc_pri_class_base: i32,
        dw_flags: u32,
        sz_exe_file: [u16; 260],
    }

    extern "system" {
        fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> *mut std::ffi::c_void;
        fn Process32FirstW(
            h_snapshot: *mut std::ffi::c_void,
            lppe: *mut ProcessEntry32W,
        ) -> i32;
        fn Process32NextW(
            h_snapshot: *mut std::ffi::c_void,
            lppe: *mut ProcessEntry32W,
        ) -> i32;
        fn CloseHandle(h_object: *mut std::ffi::c_void) -> i32;
    }

    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
    let invalid_handle = (-1_isize) as *mut std::ffi::c_void;
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot.is_null() || snapshot == invalid_handle {
        return false;
    }

    let mut entry = ProcessEntry32W {
        dw_size: std::mem::size_of::<ProcessEntry32W>() as u32,
        cnt_usage: 0,
        th32_process_id: 0,
        th32_default_heap_id: 0,
        th32_module_id: 0,
        cnt_threads: 0,
        th32_parent_process_id: 0,
        pc_pri_class_base: 0,
        dw_flags: 0,
        sz_exe_file: [0; 260],
    };

    let mut found = false;
    if unsafe { Process32FirstW(snapshot, &mut entry) } != 0 {
        loop {
            let len = entry
                .sz_exe_file
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(entry.sz_exe_file.len());
            let name = String::from_utf16_lossy(&entry.sz_exe_file[..len]).to_ascii_lowercase();
            if matches!(
                name.as_str(),
                "league of legends.exe"
                    | "leagueclient.exe"
                    | "leagueclientux.exe"
                    | "leagueclientuxrender.exe"
            ) {
                found = true;
                break;
            }
            if unsafe { Process32NextW(snapshot, &mut entry) } == 0 {
                break;
            }
        }
    }

    unsafe {
        CloseHandle(snapshot);
    }
    found
}

#[cfg(not(windows))]
pub(crate) fn is_any_league_process_running() -> bool {
    false
}

fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

pub(crate) fn build_guard_task_xml(exe_path: &Path, config_path: &Path) -> String {
    let exe = xml_escape(&exe_path.display().to_string());
    let cfg = xml_escape(&config_path.display().to_string());
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\r\n\
<Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\r\n\
  <Triggers>\r\n\
    <LogonTrigger>\r\n\
      <Enabled>true</Enabled>\r\n\
    </LogonTrigger>\r\n\
    <TimeTrigger>\r\n\
      <Repetition>\r\n\
        <Interval>PT1M</Interval>\r\n\
        <StopAtDurationEnd>false</StopAtDurationEnd>\r\n\
      </Repetition>\r\n\
      <StartBoundary>2020-01-01T00:00:00</StartBoundary>\r\n\
      <Enabled>true</Enabled>\r\n\
    </TimeTrigger>\r\n\
  </Triggers>\r\n\
  <Principals>\r\n\
    <Principal id=\"Author\">\r\n\
      <LogonType>InteractiveToken</LogonType>\r\n\
      <RunLevel>LeastPrivilege</RunLevel>\r\n\
    </Principal>\r\n\
  </Principals>\r\n\
  <Settings>\r\n\
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>\r\n\
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>\r\n\
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>\r\n\
    <AllowHardTerminate>true</AllowHardTerminate>\r\n\
    <StartWhenAvailable>true</StartWhenAvailable>\r\n\
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>\r\n\
    <IdleSettings>\r\n\
      <StopOnIdleEnd>false</StopOnIdleEnd>\r\n\
      <RestartOnIdle>false</RestartOnIdle>\r\n\
    </IdleSettings>\r\n\
    <AllowStartOnDemand>true</AllowStartOnDemand>\r\n\
    <Enabled>true</Enabled>\r\n\
    <Hidden>true</Hidden>\r\n\
    <RunOnlyIfIdle>false</RunOnlyIfIdle>\r\n\
    <WakeToRun>false</WakeToRun>\r\n\
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>\r\n\
    <Priority>7</Priority>\r\n\
  </Settings>\r\n\
  <Actions Context=\"Author\">\r\n\
    <Exec>\r\n\
      <Command>{exe}</Command>\r\n\
      <Arguments>{GUARD_CLI_ARG} &quot;{cfg}&quot;</Arguments>\r\n\
    </Exec>\r\n\
  </Actions>\r\n\
</Task>\r\n"
    )
}

#[cfg(windows)]
#[cfg_attr(test, allow(dead_code))]
fn encode_utf16le_with_bom(text: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(2 + text.len() * 2);
    bytes.extend_from_slice(&[0xFF, 0xFE]);
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    bytes
}

#[cfg(windows)]
#[cfg_attr(test, allow(dead_code))]
fn install_guard_scheduled_task(config_path: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
    let xml = build_guard_task_xml(&exe_path, config_path);
    let xml_path = config_path.with_file_name("daily_limit_guard_task.xml");
    if let Some(parent) = xml_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(&xml_path, encode_utf16le_with_bom(&xml)).map_err(|e| e.to_string())?;

    let status = Command::new("schtasks")
        .args(["/Create", "/F", "/TN", GUARD_TASK_NAME, "/XML"])
        .arg(&xml_path)
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let _ = fs::remove_file(&xml_path);

    match status {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) => Err(String::from_utf8_lossy(&out.stderr).to_string()),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(not(windows))]
fn install_guard_scheduled_task(_config_path: &Path) -> Result<(), String> {
    Ok(())
}

#[cfg(windows)]
fn remove_guard_scheduled_task() {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let _ = Command::new("schtasks")
        .args(["/Delete", "/F", "/TN", GUARD_TASK_NAME])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
}

#[cfg(not(windows))]
fn remove_guard_scheduled_task() {}

#[cfg(windows)]
#[cfg_attr(test, allow(dead_code))]
fn ensure_headless_guard_running(config_path: &Path) {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    if is_named_mutex_alive(GUARD_MUTEX_NAME) {
        return;
    }
    let Ok(exe_path) = std::env::current_exe() else {
        return;
    };
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    let _ = Command::new(exe_path)
        .arg(GUARD_CLI_ARG)
        .arg(config_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
        .spawn();
}

#[cfg(not(windows))]
fn ensure_headless_guard_running(_config_path: &Path) {}

/// Headless standalone daemon mode invoked via `--daily-limit-guard <config_path>`.
/// Runs with zero UI/WebView overhead; when the main app is closed or force-killed,
/// it enforces today's locked daily limit directly against LCU & OS processes and
/// automatically removes the scheduled task and exits once all locked plans expire.
pub fn run_headless_guard(config_path: PathBuf) {
    let Some(_guard_mutex) = acquire_named_mutex(GUARD_MUTEX_NAME) else {
        return;
    };
    let Ok(rt) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return;
    };

    rt.block_on(async move {
        let mut engine = DailyLimit::load_raw_for_guard(config_path.clone());
        let mut active_client: Option<LcuClient> = None;
        let mut last_mtime = fs::metadata(&config_path).and_then(|m| m.modified()).ok();

        loop {
            let day = current_local_day();
            let current_mtime = fs::metadata(&config_path).and_then(|m| m.modified()).ok();
            if current_mtime != last_mtime {
                last_mtime = current_mtime;
                engine.reload_data_from_disk(&day.date);
            }
            engine.ensure_current_day(&day);

            if !engine.data.enabled || !engine.data.has_active_or_future_plans(&day.date) {
                remove_guard_scheduled_task();
                break;
            }

            let Some(today_plan) = engine.data.plans.get(&day.date).cloned() else {
                // Only future plans exist; today is unrestricted. Exit cleanly until Task Scheduler
                // re-checks on the next minute / when the planned date arrives.
                break;
            };

            if is_main_app_running() {
                // Main app is alive and actively enforcing; stay quiet with zero LCU traffic.
                active_client = None;
                tokio::time::sleep(Duration::from_secs(2)).await;
                continue;
            }

            // Main app is NOT running: take over enforcement directly.
            let league_running = is_any_league_process_running();
            if !league_running {
                active_client = None;
                tokio::time::sleep(Duration::from_secs(2)).await;
                continue;
            }

            if active_client.is_none() {
                if let Ok(creds) = discovery::discover() {
                    if let Ok(client) = LcuClient::new(creds) {
                        active_client = Some(client);
                    }
                }
            }

            if let Some(client) = active_client.clone() {
                match client.get_phase().await {
                    Ok(phase) => {
                        let _ = engine.tick(&client, &phase).await;
                    }
                    Err(_) => {
                        active_client = None;
                        engine.on_disconnect();
                        if engine.data.is_today_blocked(&day.date) {
                            let outcome = tokio::task::spawn_blocking(|| {
                                terminate_league_processes(None)
                            })
                            .await
                            .unwrap_or_default();
                            if outcome.killed_any {
                                let msg = if today_plan.max_games == 0 {
                                    "今日计划上限为 0 把（当日禁玩），已直接终止英雄联盟游戏进程".to_string()
                                } else {
                                    format!(
                                        "今日已达到规定上限 {} 把，已直接终止英雄联盟游戏进程",
                                        today_plan.max_games
                                    )
                                };
                                show_kill_alert_popup(&day.date, &msg);
                            }
                        }
                    }
                }
            } else if engine.data.is_today_blocked(&day.date) || today_plan.max_games == 0 {
                // League client/game process is starting up (before LCU lockfile is even ready)
                // and today is already blocked: terminate immediately!
                let outcome =
                    tokio::task::spawn_blocking(|| terminate_league_processes(None))
                        .await
                        .unwrap_or_default();
                if outcome.killed_any {
                    let msg = if today_plan.max_games == 0 {
                        "今日计划上限为 0 把（当日禁玩），已直接终止英雄联盟游戏进程".to_string()
                    } else {
                        format!(
                            "今日已达到规定上限 {} 把，已直接终止英雄联盟游戏进程",
                            today_plan.max_games
                        )
                    };
                    show_kill_alert_popup(&day.date, &msg);
                }
            }

            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    });
}

impl DailyLimit {
    fn load_raw_for_guard(path: PathBuf) -> Self {
        let day = current_local_day();
        let mut engine = Self {
            path: Some(path.clone()),
            tracked_date: day.date.clone(),
            ..Self::default()
        };
        engine.reload_data_from_disk(&day.date);
        engine
    }

    fn reload_data_from_disk(&mut self, today: &str) {
        let Some(path) = &self.path else {
            return;
        };
        match fs::read(path) {
            Ok(bytes) => {
                if let Ok(mut parsed) = serde_json::from_slice::<DailyLimitData>(&bytes) {
                    let pruned = parsed.sanitize(today);
                    self.data = parsed;
                    if pruned {
                        let _ = self.save();
                    }
                }
            }
            Err(_) => {
                self.data = DailyLimitData::default();
            }
        }
    }
}

pub fn parse_date_ymd(value: &str) -> Option<(i32, u32, u32)> {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let year: i32 = value[0..4].parse().ok()?;
    let month: u32 = value[5..7].parse().ok()?;
    let day: u32 = value[8..10].parse().ok()?;
    if !(2020..=2100).contains(&year) || !(1..=12).contains(&month) {
        return None;
    }
    let max_day = days_in_month(year, month);
    if day < 1 || day > max_day {
        return None;
    }
    Some((year, month, day))
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

fn next_ymd(year: i32, month: u32, day: u32) -> (i32, u32, u32) {
    if day < days_in_month(year, month) {
        (year, month, day + 1)
    } else if month < 12 {
        (year, month + 1, 1)
    } else {
        (year + 1, 1, 1)
    }
}

#[cfg(windows)]
pub fn current_local_day() -> LocalDay {
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct SystemTimeWin {
        w_year: u16,
        w_month: u16,
        w_day_of_week: u16,
        w_day: u16,
        w_hour: u16,
        w_minute: u16,
        w_second: u16,
        w_milliseconds: u16,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct FileTimeWin {
        dw_low_date_time: u32,
        dw_high_date_time: u32,
    }

    extern "system" {
        fn GetLocalTime(lp_system_time: *mut SystemTimeWin);
        fn TzSpecificLocalTimeToSystemTime(
            lp_time_zone_information: *const std::ffi::c_void,
            lp_local_time: *const SystemTimeWin,
            lp_universal_time: *mut SystemTimeWin,
        ) -> i32;
        fn SystemTimeToFileTime(
            lp_system_time: *const SystemTimeWin,
            lp_file_time: *mut FileTimeWin,
        ) -> i32;
    }

    fn local_midnight_to_unix_ms(year: i32, month: u32, day: u32) -> Option<u64> {
        let local_st = SystemTimeWin {
            w_year: year as u16,
            w_month: month as u16,
            w_day: day as u16,
            ..SystemTimeWin::default()
        };
        let mut utc_st = SystemTimeWin::default();
        let ok = unsafe {
            TzSpecificLocalTimeToSystemTime(std::ptr::null(), &local_st, &mut utc_st)
        };
        if ok == 0 {
            return None;
        }
        let mut ft = FileTimeWin::default();
        if unsafe { SystemTimeToFileTime(&utc_st, &mut ft) } == 0 {
            return None;
        }
        let ticks = ((ft.dw_high_date_time as u64) << 32) | (ft.dw_low_date_time as u64);
        const WINDOWS_TO_UNIX_EPOCH_100NS: u64 = 116_444_736_000_000_000;
        ticks
            .checked_sub(WINDOWS_TO_UNIX_EPOCH_100NS)
            .map(|delta| delta / 10_000)
    }

    let mut now = SystemTimeWin::default();
    unsafe { GetLocalTime(&mut now) };
    let year = now.w_year as i32;
    let month = now.w_month as u32;
    let day = now.w_day as u32;
    let (ny, nm, nd) = next_ymd(year, month, day);

    let start_ms = local_midnight_to_unix_ms(year, month, day).unwrap_or(0);
    let end_ms = local_midnight_to_unix_ms(ny, nm, nd)
        .unwrap_or_else(|| start_ms.saturating_add(86_400_000));

    LocalDay {
        date: format!("{year:04}-{month:02}-{day:02}"),
        start_ms,
        end_ms,
    }
}

#[cfg(not(windows))]
pub fn current_local_day() -> LocalDay {
    use std::time::{SystemTime, UNIX_EPOCH};

    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let (year, month, day) = civil_from_days(days);
    let start_ms = (days as u64) * 86_400_000;
    let end_ms = start_ms + 86_400_000;
    LocalDay {
        date: format!("{year:04}-{month:02}-{day:02}"),
        start_ms,
        end_ms,
    }
}

#[cfg(not(windows))]
fn civil_from_days(days_since_epoch: i64) -> (i32, u32, u32) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = (y + i64::from(m <= 2)) as i32;
    (year, m as u32, d as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn make_day(date: &str, start_ms: u64) -> LocalDay {
        LocalDay {
            date: date.to_string(),
            start_ms,
            end_ms: start_ms + 86_400_000,
        }
    }

    #[test]
    fn default_disabled_and_requires_enable_before_locking_plan() {
        let mut engine = DailyLimit::default();
        let today = make_day("2026-12-16", 1_797_350_400_000);
        let snap = engine.snapshot_for_day(&today.date);
        assert!(!snap.enabled);
        assert!(snap.plans.is_empty());
        assert!(snap.can_disable);

        let err = engine
            .set_plan_on_date("2026-12-16".to_string(), 3, &today)
            .unwrap_err();
        assert!(err.contains("先开启"));
    }

    #[test]
    fn locked_plan_cannot_be_modified_or_disabled_until_day_ends() {
        let mut engine = DailyLimit::default();
        let day1 = make_day("2026-12-16", 1_797_350_400_000);
        let day2 = make_day("2026-12-17", 1_797_436_800_000);
        let day3 = make_day("2026-12-18", 1_797_523_200_000);

        // Enable freely and disable freely while no plans exist
        let snap = engine.set_enabled_on_date(true, &day1).unwrap();
        assert!(snap.enabled);
        assert!(snap.can_disable);
        let snap = engine.set_enabled_on_date(false, &day1).unwrap();
        assert!(!snap.enabled);

        // Re-enable and lock today + tomorrow
        engine.set_enabled_on_date(true, &day1).unwrap();
        let snap = engine
            .set_plan_on_date("2026-12-16".to_string(), 2, &day1)
            .unwrap();
        assert_eq!(snap.today_plan.as_ref().unwrap().max_games, 2);
        assert!(!snap.can_disable);

        // Modifying today's locked plan must fail
        assert!(engine
            .set_plan_on_date("2026-12-16".to_string(), 5, &day1)
            .is_err());

        // Past date must fail
        assert!(engine
            .set_plan_on_date("2026-12-15".to_string(), 2, &day1)
            .is_err());

        // Future date can be locked, and then cannot be modified either
        let snap = engine
            .set_plan_on_date("2026-12-17".to_string(), 1, &day1)
            .unwrap();
        assert_eq!(snap.plans.len(), 2);
        assert!(engine
            .set_plan_on_date("2026-12-17".to_string(), 4, &day1)
            .is_err());

        // Cannot disable while plans are active/upcoming
        assert!(engine.set_enabled_on_date(false, &day1).is_err());

        // Next day: day1 plan expires, day2 plan becomes active and still blocks disabling
        assert!(engine.ensure_current_day(&day2));
        let snap2 = engine.snapshot_for_day(&day2.date);
        assert_eq!(snap2.plans.len(), 1);
        assert_eq!(snap2.today_plan.as_ref().unwrap().date, "2026-12-17");
        assert_eq!(snap2.today_plan.as_ref().unwrap().max_games, 1);
        assert!(!snap2.can_disable);
        assert!(engine.set_enabled_on_date(false, &day2).is_err());

        // Day after tomorrow: all locked plans have ended, disabling is allowed again
        assert!(engine.ensure_current_day(&day3));
        let snap3 = engine.snapshot_for_day(&day3.date);
        assert!(snap3.plans.is_empty());
        assert!(snap3.today_plan.is_none());
        assert!(snap3.can_disable);
        assert!(!engine.set_enabled_on_date(false, &day3).unwrap().enabled);
    }

    #[test]
    fn extract_today_games_filters_date_remake_and_practice() {
        let start = 1_797_350_400_000_u64;
        let end = start + 86_400_000;
        let games = vec![
            // Valid game today
            json!({
                "gameId": 1001,
                "gameCreation": start + 3_600_000,
                "gameDuration": 1800,
                "gameMode": "CLASSIC",
                "participantIdentities": [{ "participantId": 1, "player": { "puuid": "me" } }],
                "participants": [{ "participantId": 1, "stats": { "gameEndedInEarlySurrender": false } }]
            }),
            // Remake today (< 300s and early surrender) -> excluded
            json!({
                "gameId": 1002,
                "gameCreation": start + 7_200_000,
                "gameDuration": 190,
                "gameMode": "CLASSIC",
                "participantIdentities": [{ "participantId": 1, "player": { "puuid": "me" } }],
                "participants": [{ "participantId": 1, "stats": { "gameEndedInEarlySurrender": true } }]
            }),
            // Practice tool today -> excluded
            json!({
                "gameId": 1003,
                "gameCreation": start + 9_000_000,
                "gameDuration": 600,
                "gameMode": "PRACTICETOOL",
                "participantIdentities": [{ "participantId": 1, "player": { "puuid": "me" } }],
                "participants": [{ "participantId": 1, "stats": { "gameEndedInEarlySurrender": false } }]
            }),
            // Yesterday's game -> excluded
            json!({
                "gameId": 1000,
                "gameCreation": start - 60_000,
                "gameDuration": 1500,
                "gameMode": "ARAM",
                "participantIdentities": [{ "participantId": 1, "player": { "puuid": "me" } }],
                "participants": [{ "participantId": 1, "stats": { "gameEndedInEarlySurrender": false } }]
            }),
            // Second valid game today
            json!({
                "gameId": 1004,
                "gameCreation": start + 12_000_000,
                "gameDuration": 1100,
                "gameMode": "ARAM",
                "participantIdentities": [{ "participantId": 1, "player": { "puuid": "me" } }],
                "participants": [{ "participantId": 1, "stats": { "gameEndedInEarlySurrender": false } }]
            }),
        ];

        let (ids, more) = extract_today_game_ids(&games, "me", start, end);
        assert_eq!(ids, vec![1001, 1004]);
        assert!(!more);
    }

    #[test]
    fn limit_exceeded_logic_allows_last_game_and_kills_client_once_reached() {
        // Max 2 games:
        // Played 1 -> queuing or playing game #2 is allowed
        assert!(!is_limit_exceeded(1, 2, "None"));
        assert!(!is_limit_exceeded(1, 2, "Lobby"));
        assert!(!is_limit_exceeded(1, 2, "Matchmaking"));
        assert!(!is_limit_exceeded(1, 2, "InProgress"));

        // Played 2 -> post-game scoreboard of the 2nd game is allowed,
        // but Lobby / None / Matchmaking / ChampSelect / InProgress immediately kill the client
        assert!(!is_limit_exceeded(2, 2, "WaitingForStats"));
        assert!(!is_limit_exceeded(2, 2, "PreEndOfGame"));
        assert!(!is_limit_exceeded(2, 2, "EndOfGame"));
        assert!(is_limit_exceeded(2, 2, "None"));
        assert!(is_limit_exceeded(2, 2, "Lobby"));
        assert!(is_limit_exceeded(2, 2, "Matchmaking"));
        assert!(is_limit_exceeded(2, 2, "ReadyCheck"));
        assert!(is_limit_exceeded(2, 2, "ChampSelect"));
        assert!(is_limit_exceeded(2, 2, "InProgress"));

        // Already strictly over limit -> blocked in every phase including EndOfGame
        assert!(is_limit_exceeded(3, 2, "None"));
        assert!(is_limit_exceeded(3, 2, "Lobby"));
        assert!(is_limit_exceeded(3, 2, "EndOfGame"));

        // Max 0 games -> blocked immediately in every phase
        assert!(is_limit_exceeded(0, 0, "None"));
        assert!(is_limit_exceeded(0, 0, "Lobby"));
        assert!(is_limit_exceeded(0, 0, "Matchmaking"));
        assert!(is_limit_exceeded(0, 0, "EndOfGame"));
    }

    #[test]
    fn current_local_day_brackets_now_ms() {
        let day = current_local_day();
        let now = now_ms();
        assert_eq!(day.date.len(), 10);
        assert!(parse_date_ymd(&day.date).is_some());
        assert!(day.start_ms > 1_700_000_000_000);
        assert!(day.end_ms > day.start_ms);
        assert!(now >= day.start_ms && now < day.end_ms);
    }

    #[test]
    fn validates_calendar_dates_including_leap_years() {
        assert_eq!(parse_date_ymd("2028-02-29"), Some((2028, 2, 29)));
        assert_eq!(parse_date_ymd("2026-02-29"), None);
        assert_eq!(parse_date_ymd("2026-13-01"), None);
        assert_eq!(parse_date_ymd("2026-12-31"), Some((2026, 12, 31)));
        assert_eq!(parse_date_ymd("invalid"), None);
    }

    #[test]
    fn blocked_date_and_exit_lock_track_active_today_plan_and_expire_next_day() {
        let mut engine = DailyLimit::default();
        let day1 = make_day("2026-12-17", 1_797_436_800_000);
        let day2 = make_day("2026-12-18", 1_797_523_200_000);

        engine.set_enabled_on_date(true, &day1).unwrap();
        assert!(engine.snapshot_for_day(&day1.date).can_exit_app);

        // Scheduling only a future plan keeps guard active but does not lock today's exit
        engine
            .set_plan_on_date("2026-12-18".to_string(), 1, &day1)
            .unwrap();
        let s1 = engine.snapshot_for_day(&day1.date);
        assert!(s1.can_exit_app);
        assert!(s1.guard_active);
        assert!(!engine.data.is_today_blocked(&day1.date));

        // Locking a 0-game plan for today immediately blocks today and locks app exit
        let s2 = engine
            .set_plan_on_date("2026-12-17".to_string(), 0, &day1)
            .unwrap();
        assert!(!s2.can_exit_app);
        assert!(s2.limit_reached);
        assert!(engine.data.is_today_blocked(&day1.date));

        // On day2, day1's blocked_date clears and day2's plan locks day2 exit
        engine.ensure_current_day(&day2);
        assert_eq!(engine.data.blocked_date, None);
        let s3 = engine.snapshot_for_day(&day2.date);
        assert!(!s3.can_exit_app);
        assert!(s3.guard_active);
    }

    #[test]
    fn guard_task_xml_escapes_paths_and_enables_battery_and_logon() {
        let xml = build_guard_task_xml(
            Path::new(r"F:\010 projects\英雄联盟助手\lol-skin-assistant.exe"),
            Path::new(r"C:\Users\A&B\AppData\Roaming\xiayin\daily_limit.json"),
        );
        assert!(xml.contains("F:\\010 projects\\英雄联盟助手\\lol-skin-assistant.exe"));
        assert!(xml.contains("C:\\Users\\A&amp;B\\AppData\\Roaming\\xiayin\\daily_limit.json"));
        assert!(xml.contains("<LogonTrigger>"));
        assert!(xml.contains("<Interval>PT1M</Interval>"));
        assert!(xml.contains("<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>"));
        assert!(xml.contains("--daily-limit-guard"));
        // Verify process snapshot helper runs cleanly on host OS
        let _ = is_any_league_process_running();
        let body = format_kill_alert_body("2026-12-17", "今日已达到上限 2 把，已直接终止英雄联盟游戏进程");
        assert!(body.contains("2026-12-17"));
        assert!(body.contains("已直接终止英雄联盟游戏进程"));
    }
}

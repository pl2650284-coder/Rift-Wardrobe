use crate::{
    auto_champ_config::{
        self, AutoChampConfig, AutoChampConfigSnapshot, ChampionPresetEntry, SummonerSpellsPreset,
    },
    auto_gameflow::{AutoGameflow, AutoGameflowConfig, AutoGameflowSnapshot},
    auto_select::{AutoSelect, AutoSelectConfig, AutoSelectSnapshot},
    automation::{AutoAccept, AutomationSnapshot},
    daily_limit::{DailyLimit, DailyLimitSnapshot},
    db::{Database, EncounteredGame, SavedPlayer},
    discovery,
    lcu::LcuClient,
    lcu_ws::{self, LcuEvent},
    live_client::{self, LiveGameTimerSnapshot},
    match_history::{GameAssetMaps, MatchDetail, MatchTimeline, PlayerDetail, SummonerOverview},
    models::{AppSnapshot, ApplyResult},
    ongoing_game::{self, OngoingGameSnapshot},
    profile::{PlayerProfile, ProfileMatch},
    toolkit::{ClaimRewardsResult, FriendItem, SettingsFileStatus},
};
use rand::seq::SliceRandom;
use serde::Serialize;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc,
    },
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager};
use tokio::{
    sync::{broadcast, Mutex, Notify, OwnedSemaphorePermit, RwLock, Semaphore},
    task::JoinHandle,
};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeStatus {
    pub ws_connected: bool,
    pub connection_epoch: u64,
    pub session_epoch: u64,
}

pub struct RuntimeState {
    snapshot: RwLock<AppSnapshot>,
    client: RwLock<Option<Arc<LcuClient>>>,
    write_guard: Mutex<()>,
    image_cache: RwLock<HashMap<String, String>>,
    automation: Mutex<AutoAccept>,
    auto_select: Mutex<AutoSelect>,
    auto_gameflow: Mutex<AutoGameflow>,
    auto_champ_config: Mutex<AutoChampConfig>,
    daily_limit: Mutex<DailyLimit>,
    daily_limit_exit_locked: AtomicBool,
    auto_popup_companion: AtomicBool,
    companion_always_on_top: AtomicBool,
    connection_epoch: AtomicU64,
    session_epoch: AtomicU64,
    low_priority_reads: Arc<Semaphore>,
    lcu_events: broadcast::Sender<LcuEvent>,
    ws_connected: Arc<AtomicBool>,
    ws_wake: Arc<Notify>,
    ws_task: Mutex<Option<JoinHandle<()>>>,
    db: RwLock<Option<Arc<Database>>>,
}

impl RuntimeState {
    pub fn new() -> Self {
        let (lcu_events, _) = broadcast::channel(256);
        Self {
            snapshot: RwLock::new(AppSnapshot::disconnected(None)),
            client: RwLock::new(None),
            write_guard: Mutex::new(()),
            image_cache: RwLock::new(HashMap::new()),
            automation: Mutex::new(AutoAccept::default()),
            auto_select: Mutex::new(AutoSelect::default()),
            auto_gameflow: Mutex::new(AutoGameflow::default()),
            auto_champ_config: Mutex::new(AutoChampConfig::default()),
            daily_limit: Mutex::new(DailyLimit::default()),
            daily_limit_exit_locked: AtomicBool::new(false),
            auto_popup_companion: AtomicBool::new(true),
            companion_always_on_top: AtomicBool::new(true),
            connection_epoch: AtomicU64::new(0),
            session_epoch: AtomicU64::new(0),
            low_priority_reads: Arc::new(Semaphore::new(2)),
            lcu_events,
            ws_connected: Arc::new(AtomicBool::new(false)),
            ws_wake: Arc::new(Notify::new()),
            ws_task: Mutex::new(None),
            db: RwLock::new(None),
        }
    }

    pub fn configure_database(&self, path: PathBuf) -> Result<(), String> {
        let db = Arc::new(Database::open(&path)?);
        let mut guard = self.db.try_write().map_err(|_| "数据库正在初始化")?;
        *guard = Some(db);
        Ok(())
    }

    pub async fn database(&self) -> Result<Arc<Database>, String> {
        self.db
            .read()
            .await
            .clone()
            .ok_or_else(|| "本地数据库尚未初始化".to_string())
    }

    pub fn status(&self) -> RuntimeStatus {
        RuntimeStatus {
            ws_connected: self.ws_connected.load(Ordering::Relaxed),
            connection_epoch: self.connection_epoch.load(Ordering::Relaxed),
            session_epoch: self.session_epoch.load(Ordering::Relaxed),
        }
    }

    pub async fn acquire_low_priority_read(&self) -> Result<OwnedSemaphorePermit, String> {
        self.low_priority_reads
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| "后台读取通道已关闭".to_string())
    }

    #[allow(dead_code)]
    pub fn subscribe_lcu_events(&self) -> broadcast::Receiver<LcuEvent> {
        self.lcu_events.subscribe()
    }

    pub async fn upsert_saved_player(
        &self,
        puuid: String,
        self_puuid: String,
        tag: String,
        note: String,
    ) -> Result<SavedPlayer, String> {
        let db = self.database().await?;
        tauri::async_runtime::spawn_blocking(move || db.upsert_saved_player(&puuid, &self_puuid, &tag, &note))
            .await
            .map_err(|_| "数据库任务异常".to_string())?
    }

    pub async fn delete_saved_player(&self, puuid: String, self_puuid: String) -> Result<(), String> {
        let db = self.database().await?;
        tauri::async_runtime::spawn_blocking(move || db.delete_saved_player(&puuid, &self_puuid))
            .await
            .map_err(|_| "数据库任务异常".to_string())?
    }

    pub async fn get_saved_player(
        &self,
        puuid: String,
        self_puuid: String,
    ) -> Result<Option<SavedPlayer>, String> {
        let db = self.database().await?;
        tauri::async_runtime::spawn_blocking(move || db.get_saved_player(&puuid, &self_puuid))
            .await
            .map_err(|_| "数据库任务异常".to_string())?
    }

    pub async fn list_saved_players(&self, self_puuid: String) -> Result<Vec<SavedPlayer>, String> {
        let db = self.database().await?;
        tauri::async_runtime::spawn_blocking(move || db.list_saved_players(&self_puuid))
            .await
            .map_err(|_| "数据库任务异常".to_string())?
    }

    pub async fn record_encountered_game(&self, item: EncounteredGame) -> Result<(), String> {
        let db = self.database().await?;
        tauri::async_runtime::spawn_blocking(move || db.record_encountered_game(&item))
            .await
            .map_err(|_| "数据库任务异常".to_string())?
    }

    pub async fn list_encountered_games(
        &self,
        self_puuid: String,
        puuid: String,
        limit: usize,
    ) -> Result<Vec<EncounteredGame>, String> {
        let db = self.database().await?;
        tauri::async_runtime::spawn_blocking(move || db.list_encountered_games(&self_puuid, &puuid, limit))
            .await
            .map_err(|_| "数据库任务异常".to_string())?
    }

    pub async fn toolkit_restart_ux(&self) -> Result<(), String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        client.restart_ux().await.map_err(|e| e.to_string())
    }

    pub async fn toolkit_play_again(&self) -> Result<(), String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        client.play_again().await.map_err(|e| e.to_string())
    }

    pub async fn toolkit_leave_lobby(&self) -> Result<(), String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        client.leave_lobby().await.map_err(|e| e.to_string())
    }

    pub async fn search_player(&self, query: String) -> Result<SummonerOverview, String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        let _permit = self.acquire_low_priority_read().await?;
        client.search_player(&query).await
    }

    pub async fn get_player_detail(
        &self,
        puuid: String,
        beg_index: usize,
        end_index: usize,
    ) -> Result<PlayerDetail, String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        let _permit = self.acquire_low_priority_read().await?;
        let mut detail = client.get_player_detail_raw(&puuid, beg_index, end_index).await?;
        if !detail.self_puuid.is_empty() {
            if let Ok(db) = self.database().await {
                let target_puuid = detail.summoner.puuid.clone();
                let self_puuid = detail.self_puuid.clone();
                if let Ok((saved, encountered)) = tauri::async_runtime::spawn_blocking(move || {
                    let saved = db.get_saved_player(&target_puuid, &self_puuid).ok().flatten();
                    let encountered = db
                        .list_encountered_games(&self_puuid, &target_puuid, 20)
                        .unwrap_or_default();
                    (saved, encountered)
                })
                .await
                {
                    detail.saved = saved;
                    detail.encountered = encountered;
                }
            }
        }
        Ok(detail)
    }

    pub async fn get_match_detail(&self, game_id: u64) -> Result<MatchDetail, String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        let _permit = self.acquire_low_priority_read().await?;
        client.get_match_detail(game_id).await
    }

    pub async fn get_match_timeline(&self, game_id: u64) -> Result<MatchTimeline, String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        let _permit = self.acquire_low_priority_read().await?;
        client.get_match_timeline(game_id).await
    }

    pub async fn get_game_asset_maps(&self) -> Result<GameAssetMaps, String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        let _permit = self.acquire_low_priority_read().await?;
        client.get_game_asset_maps().await
    }

    pub async fn get_profile_matches(
        &self,
        beg_index: usize,
        end_index: usize,
    ) -> Result<Vec<ProfileMatch>, String> {
        let _permit = self.acquire_low_priority_read().await?;
        let epoch = self.connection_epoch.load(Ordering::Relaxed);
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        let matches = client.get_profile_matches(beg_index, end_index).await?;
        if self.connection_epoch.load(Ordering::Relaxed) != epoch
            || !self.client().await.is_some_and(|current| Arc::ptr_eq(&client, &current))
        {
            return Err("CLIENT_DISCONNECTED: 客户端连接已变化，请重新读取".to_string());
        }
        Ok(matches)
    }

    pub async fn get_ongoing_game(&self) -> Result<OngoingGameSnapshot, String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        let db = self.db.read().await.clone();
        ongoing_game::build_ongoing_game(client, self.low_priority_reads.clone(), db).await
    }

    pub async fn send_champ_select_chat(&self, message: String) -> Result<(), String> {
        let trimmed = message.trim();
        if trimmed.is_empty() {
            return Err("发送内容不能为空".to_string());
        }
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        let phase = client
            .get_phase()
            .await
            .map_err(|_| "无法确认客户端阶段".to_string())?;
        if phase != "ChampSelect" {
            return Err("仅允许在英雄选择阶段发送到选人频道".to_string());
        }
        let chat_id = client
            .get_champ_select_chat_id()
            .await
            .map_err(|_| "无法读取选人聊天室".to_string())?
            .ok_or_else(|| "当前选人频道尚未就绪".to_string())?;
        for chunk in trimmed
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
        {
            client
                .send_chat_message(&chat_id, chunk)
                .await
                .map_err(|_| "发送到选人频道失败".to_string())?;
            tokio::time::sleep(Duration::from_millis(120)).await;
        }
        Ok(())
    }

    pub fn auto_popup_companion(&self) -> bool {
        self.auto_popup_companion.load(Ordering::Relaxed)
    }

    pub fn set_auto_popup_companion(&self, enabled: bool) {
        self.auto_popup_companion.store(enabled, Ordering::Relaxed);
    }

    pub fn companion_always_on_top(&self) -> bool {
        self.companion_always_on_top.load(Ordering::Relaxed)
    }

    pub fn set_companion_always_on_top(&self, enabled: bool) {
        self.companion_always_on_top.store(enabled, Ordering::Relaxed);
    }

    pub async fn snapshot(&self) -> AppSnapshot {
        self.snapshot.read().await.clone()
    }

    pub fn configure_automation(&self, path: PathBuf) -> Result<(), String> {
        let mut automation = self.automation.try_lock().map_err(|_| "自动接受设置正在使用")?;
        *automation = AutoAccept::load(path);
        Ok(())
    }

    pub fn configure_auto_select(&self, path: PathBuf) -> Result<(), String> {
        let mut engine = self.auto_select.try_lock().map_err(|_| "自动选禁设置正在使用")?;
        *engine = AutoSelect::load(path);
        Ok(())
    }

    pub fn configure_auto_gameflow(&self, path: PathBuf) -> Result<(), String> {
        let mut engine = self.auto_gameflow.try_lock().map_err(|_| "流程自动化设置正在使用")?;
        *engine = AutoGameflow::load(path);
        Ok(())
    }

    pub fn configure_auto_champ_config(&self, path: PathBuf) -> Result<(), String> {
        let mut engine = self.auto_champ_config.try_lock().map_err(|_| "英雄配置正在使用")?;
        *engine = AutoChampConfig::load(path);
        Ok(())
    }

    pub fn configure_daily_limit(&self, path: PathBuf) -> Result<(), String> {
        let mut engine = self.daily_limit.try_lock().map_err(|_| "每日限局设置正在使用")?;
        let mut loaded = DailyLimit::load(path);
        let exit_locked = !loaded.can_exit_app();
        *engine = loaded;
        self.daily_limit_exit_locked.store(exit_locked, Ordering::Relaxed);
        Ok(())
    }

    pub fn is_exit_locked(&self) -> bool {
        self.daily_limit_exit_locked.load(Ordering::Relaxed)
    }

    pub async fn daily_limit_snapshot(&self) -> DailyLimitSnapshot {
        let mut engine = self.daily_limit.lock().await;
        let snap = engine.snapshot();
        self.daily_limit_exit_locked.store(!snap.can_exit_app, Ordering::Relaxed);
        snap
    }

    pub async fn set_daily_limit_enabled(
        &self,
        app: &AppHandle,
        enabled: bool,
    ) -> Result<DailyLimitSnapshot, String> {
        let mut engine = self.daily_limit.lock().await;
        let snap = engine.set_enabled(enabled)?;
        self.daily_limit_exit_locked.store(!snap.can_exit_app, Ordering::Relaxed);
        drop(engine);
        let _ = app.emit("daily-limit-changed", &snap);
        self.ws_wake.notify_one();
        Ok(snap)
    }

    pub async fn set_daily_limit_plan(
        &self,
        app: &AppHandle,
        date: String,
        max_games: u32,
    ) -> Result<DailyLimitSnapshot, String> {
        let mut engine = self.daily_limit.lock().await;
        let snap = engine.set_plan(date, max_games)?;
        self.daily_limit_exit_locked.store(!snap.can_exit_app, Ordering::Relaxed);
        drop(engine);
        let _ = app.emit("daily-limit-changed", &snap);
        self.ws_wake.notify_one();
        Ok(snap)
    }

    pub async fn refresh_daily_limit(
        &self,
        app: &AppHandle,
    ) -> Result<DailyLimitSnapshot, String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        let _permit = self.acquire_low_priority_read().await?;
        let mut engine = self.daily_limit.lock().await;
        let snap = engine.refresh_from_client(&client).await?;
        self.daily_limit_exit_locked.store(!snap.can_exit_app, Ordering::Relaxed);
        drop(engine);
        let _ = app.emit("daily-limit-changed", &snap);
        self.ws_wake.notify_one();
        Ok(snap)
    }

    pub async fn auto_champ_config_snapshot(&self) -> AutoChampConfigSnapshot {
        self.auto_champ_config.lock().await.snapshot()
    }

    pub async fn set_auto_champ_config_enabled(
        &self,
        app: &AppHandle,
        enabled: bool,
    ) -> Result<AutoChampConfigSnapshot, String> {
        let mut engine = self.auto_champ_config.lock().await;
        let snap = engine.set_enabled(enabled)?;
        drop(engine);
        let _ = app.emit("auto-champ-config-changed", &snap);
        Ok(snap)
    }

    pub async fn upsert_champ_preset(
        &self,
        app: &AppHandle,
        entry: ChampionPresetEntry,
    ) -> Result<AutoChampConfigSnapshot, String> {
        let mut engine = self.auto_champ_config.lock().await;
        let snap = engine.upsert_preset(entry)?;
        drop(engine);
        let _ = app.emit("auto-champ-config-changed", &snap);
        Ok(snap)
    }

    pub async fn delete_champ_preset(
        &self,
        app: &AppHandle,
        champion_id: i64,
        mode: String,
    ) -> Result<AutoChampConfigSnapshot, String> {
        let mut engine = self.auto_champ_config.lock().await;
        let snap = engine.delete_preset(champion_id, &mode)?;
        drop(engine);
        let _ = app.emit("auto-champ-config-changed", &snap);
        Ok(snap)
    }

    pub async fn capture_current_champ_config(
        &self,
        app: &AppHandle,
        champion_id: i64,
        mode: String,
    ) -> Result<AutoChampConfigSnapshot, String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        let current_page = client.get_current_perk_page().await.ok().flatten();
        let runes = current_page
            .as_ref()
            .and_then(|val| auto_champ_config::parse_perk_page(val, &format!("英雄 #{champion_id}")));
        let selection = client.get_my_selection().await.ok().flatten();
        let spells = selection.as_ref().and_then(|sel| {
            let s1 = sel.get("spell1Id").and_then(|v| v.as_i64()).filter(|id| *id > 0)?;
            let s2 = sel.get("spell2Id").and_then(|v| v.as_i64()).filter(|id| *id > 0)?;
            (s1 != s2).then_some(SummonerSpellsPreset {
                spell1_id: s1,
                spell2_id: s2,
            })
        });
        if runes.is_none() && spells.is_none() {
            return Err("未读取到当前符文页或选人技能，请先在客户端配置好符文".to_string());
        }
        let mut engine = self.auto_champ_config.lock().await;
        let existing = engine.snapshot().data.lookup(champion_id, &mode).cloned();
        let entry = ChampionPresetEntry {
            champion_id,
            mode: auto_champ_config::normalize_mode(&mode).to_string(),
            runes: runes.or_else(|| existing.as_ref().and_then(|e| e.runes.clone())),
            spells: spells.or_else(|| existing.as_ref().and_then(|e| e.spells.clone())),
        };
        let snap = engine.upsert_preset(entry)?;
        drop(engine);
        let _ = app.emit("auto-champ-config-changed", &snap);
        Ok(snap)
    }

    pub async fn import_recommended_runes(
        &self,
        app: &AppHandle,
        champion_id: i64,
        mode: String,
    ) -> Result<AutoChampConfigSnapshot, String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        let normalized = auto_champ_config::normalize_mode(&mode);
        let map_id = if normalized == "aram" { 12 } else { 11 };
        let page = client
            .get_recommended_perk_page(champion_id, map_id)
            .await
            .map_err(|_| "无法读取官方推荐符文".to_string())?
            .ok_or_else(|| "客户端未返回该英雄的官方推荐符文".to_string())?;
        let runes = auto_champ_config::parse_recommended_page(&page, &format!("推荐符文 #{champion_id}"))
            .ok_or_else(|| "官方推荐符文格式暂不支持".to_string())?;
        let mut engine = self.auto_champ_config.lock().await;
        let existing = engine.snapshot().data.lookup(champion_id, normalized).cloned();
        let entry = ChampionPresetEntry {
            champion_id,
            mode: normalized.to_string(),
            runes: Some(runes),
            spells: existing.and_then(|e| e.spells),
        };
        let snap = engine.upsert_preset(entry)?;
        drop(engine);
        let _ = app.emit("auto-champ-config-changed", &snap);
        Ok(snap)
    }

    pub async fn apply_champ_preset_now(
        &self,
        app: &AppHandle,
        champion_id: i64,
        mode: String,
    ) -> Result<AutoChampConfigSnapshot, String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        let mut engine = self.auto_champ_config.lock().await;
        let snap = engine.apply_now(&client, champion_id, &mode).await?;
        drop(engine);
        let _ = app.emit("auto-champ-config-changed", &snap);
        Ok(snap)
    }

    pub async fn get_live_game_timers(&self) -> LiveGameTimerSnapshot {
        live_client::fetch_live_game_timers().await
    }

    pub async fn toolkit_create_queue_lobby(&self, queue_id: u64) -> Result<(), String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        client.create_queue_lobby(queue_id).await
    }

    pub async fn toolkit_create_practice_5v5(&self, lobby_name: String) -> Result<(), String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        client.create_practice_5v5(&lobby_name).await
    }

    pub async fn toolkit_add_bot(
        &self,
        champion_id: i64,
        difficulty: String,
        team_id: String,
    ) -> Result<(), String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        client.add_custom_bot(champion_id, &difficulty, &team_id).await
    }

    pub async fn toolkit_spectate_player(&self, query: String) -> Result<String, String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        client.spectate_player_by_query(&query).await
    }

    pub async fn toolkit_set_background_skin(&self, skin_id: i64) -> Result<(), String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        client.set_profile_background_skin(skin_id).await
    }

    pub async fn toolkit_set_fake_rank(
        &self,
        queue: String,
        tier: String,
        division: String,
    ) -> Result<(), String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        client.set_fake_rank(&queue, &tier, &division).await
    }

    pub async fn toolkit_set_availability(&self, availability: String) -> Result<(), String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        client.set_chat_availability(&availability).await
    }

    pub async fn toolkit_set_status_message(&self, message: String) -> Result<(), String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        client.set_chat_status_message(&message).await
    }

    pub async fn toolkit_claim_rewards(&self) -> Result<ClaimRewardsResult, String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        client.claim_all_rewards().await
    }

    pub async fn toolkit_list_friends(&self) -> Result<Vec<FriendItem>, String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        let _permit = self.acquire_low_priority_read().await?;
        client.list_friends().await
    }

    pub async fn toolkit_delete_friends(&self, ids: Vec<String>) -> Result<usize, String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        client.delete_friends(&ids).await
    }

    pub async fn toolkit_get_settings_readonly(&self) -> Result<SettingsFileStatus, String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        client.get_persisted_settings_status().await
    }

    pub async fn toolkit_set_settings_readonly(
        &self,
        readonly: bool,
    ) -> Result<SettingsFileStatus, String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        client.set_persisted_settings_readonly(readonly).await
    }

    pub async fn auto_select_snapshot(&self) -> AutoSelectSnapshot {
        self.auto_select.lock().await.snapshot()
    }

    pub async fn set_auto_select_config(
        &self,
        app: &AppHandle,
        config: AutoSelectConfig,
    ) -> Result<AutoSelectSnapshot, String> {
        let mut engine = self.auto_select.lock().await;
        let snapshot = engine.update_config(config)?;
        drop(engine);
        let _ = app.emit("auto-select-changed", &snapshot);
        Ok(snapshot)
    }

    pub async fn set_auto_select_paused(
        &self,
        app: &AppHandle,
        paused: bool,
    ) -> AutoSelectSnapshot {
        let mut engine = self.auto_select.lock().await;
        let snapshot = engine.set_paused_this_game(paused);
        drop(engine);
        let _ = app.emit("auto-select-changed", &snapshot);
        snapshot
    }

    pub async fn auto_gameflow_snapshot(&self) -> AutoGameflowSnapshot {
        self.auto_gameflow.lock().await.snapshot()
    }

    pub async fn set_auto_gameflow_config(
        &self,
        app: &AppHandle,
        config: AutoGameflowConfig,
    ) -> Result<AutoGameflowSnapshot, String> {
        let mut engine = self.auto_gameflow.lock().await;
        let snapshot = engine.update_config(config)?;
        drop(engine);
        let _ = app.emit("auto-gameflow-changed", &snapshot);
        Ok(snapshot)
    }

    pub async fn get_champion_catalog(&self) -> Result<Vec<(i64, String)>, String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        let _permit = self.acquire_low_priority_read().await?;
        client
            .get_champion_summary()
            .await
            .map_err(|_| "无法读取英雄列表".to_string())
    }

    pub async fn bench_swap_champion(&self, champion_id: i64) -> Result<(), String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        client.bench_swap_or_pick(champion_id).await?;
        self.ws_wake.notify_one();
        Ok(())
    }

    pub async fn bench_reroll(&self, grab_back: bool) -> Result<(), String> {
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        client.bench_reroll(grab_back).await?;
        self.ws_wake.notify_one();
        Ok(())
    }

    pub async fn automation_snapshot(&self) -> AutomationSnapshot {
        self.automation.lock().await.snapshot()
    }

    pub async fn set_auto_accept(&self, app: &AppHandle, enabled: bool, delay_seconds: Option<u8>) -> Result<AutomationSnapshot, String> {
        let mut automation = self.automation.lock().await;
        let snapshot = match delay_seconds {
            Some(seconds) => automation.set_settings(enabled, seconds)?,
            None => automation.set_enabled(enabled)?,
        };
        drop(automation);
        let _ = app.emit("automation-changed", &snapshot);
        Ok(snapshot)
    }

    async fn process_automation(&self, app: &AppHandle, client: &LcuClient, phase: &str) {
        let (daily_changed, daily_triggered, daily_snap, quota_blocking) = {
            let mut limit = self.daily_limit.lock().await;
            let (changed, triggered) = limit.tick(client, phase).await;
            let blocking = limit.is_quota_blocking();
            let exit_locked = !limit.can_exit_app();
            self.daily_limit_exit_locked.store(exit_locked, Ordering::Relaxed);
            let snap = (changed || triggered.is_some()).then(|| limit.snapshot());
            (changed, triggered, snap, blocking)
        };
        if let Some(snap) = daily_snap {
            if daily_changed || daily_triggered.is_some() {
                let _ = app.emit("daily-limit-changed", &snap);
            }
        }
        if let Some(event) = daily_triggered {
            let _ = app.emit("daily-limit-triggered", &event);
            return;
        }

        if !quota_blocking {
            let mut automation = self.automation.lock().await;
            let before = automation.snapshot().revision;
            automation.tick(client, phase).await;
            let next = automation.snapshot();
            drop(automation);
            if next.revision != before {
                let _ = app.emit("automation-changed", &next);
            }
        }

        let mut auto_select = self.auto_select.lock().await;
        if auto_select.tick(client, phase).await {
            let snap = auto_select.snapshot();
            drop(auto_select);
            let _ = app.emit("auto-select-changed", &snap);
        }

        if !quota_blocking {
            let mut auto_gameflow = self.auto_gameflow.lock().await;
            if auto_gameflow.tick(client, phase).await {
                let snap = auto_gameflow.snapshot();
                drop(auto_gameflow);
                let _ = app.emit("auto-gameflow-changed", &snap);
            }
        }

        let current_snap = self.snapshot.read().await.clone();
        let mut champ_cfg = self.auto_champ_config.lock().await;
        if champ_cfg
            .tick(
                client,
                phase,
                current_snap.context_id.as_deref(),
                current_snap.champion_id,
                current_snap.bench.as_ref().is_some_and(|b| b.enabled),
            )
            .await
        {
            let snap = champ_cfg.snapshot();
            drop(champ_cfg);
            let _ = app.emit("auto-champ-config-changed", &snap);
        }
    }

    pub async fn profile(&self) -> Result<PlayerProfile, String> {
        let _permit = self.acquire_low_priority_read().await?;
        let epoch = self.connection_epoch.load(Ordering::Relaxed);
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 请先启动并登录英雄联盟客户端".to_string())?;
        let profile = client.get_profile().await?;
        if self.connection_epoch.load(Ordering::Relaxed) != epoch
            || !self.client().await.is_some_and(|current| Arc::ptr_eq(&client, &current))
        {
            return Err("CLIENT_DISCONNECTED: 客户端连接已变化，请重新读取个人信息".to_string());
        }
        Ok(profile)
    }

    async fn client(&self) -> Option<Arc<LcuClient>> {
        self.client.read().await.clone()
    }

    async fn set_client(&self, client: Option<Arc<LcuClient>>) {
        self.connection_epoch.fetch_add(1, Ordering::Relaxed);
        if let Some(old_ws) = self.ws_task.lock().await.take() {
            old_ws.abort();
        }
        self.ws_connected.store(false, Ordering::Relaxed);
        *self.client.write().await = client.clone();
        match client {
            Some(active) => {
                let handle = lcu_ws::spawn_ws_listener(
                    active.credentials(),
                    self.lcu_events.clone(),
                    self.ws_wake.clone(),
                    self.ws_connected.clone(),
                );
                *self.ws_task.lock().await = Some(handle);
            }
            None => {
                self.image_cache.write().await.clear();
                self.automation.lock().await.reset_offer();
                self.daily_limit.lock().await.on_disconnect();
            }
        }
    }

    pub async fn reconnect(&self) {
        self.set_client(None).await;
    }

    pub async fn clear_image_cache(&self) {
        self.image_cache.write().await.clear();
    }

    pub async fn apply_skin(
        &self,
        app: &AppHandle,
        skin_id: i64,
        expected_context_id: Option<&str>,
    ) -> Result<ApplyResult, String> {
        let _guard = self
            .write_guard
            .try_lock()
            .map_err(|_| "WRITE_IN_PROGRESS: 另一个皮肤选择仍在确认中".to_string())?;
        let client = self
            .client()
            .await
            .ok_or_else(|| "CLIENT_DISCONNECTED: 尚未连接到英雄联盟客户端".to_string())?;
        let result = client.apply_skin(skin_id, expected_context_id).await?;
        if result.status == "success" {
            let mut confirmed = self.snapshot().await;
            if expected_context_id.is_none()
                || confirmed.context_id.as_deref() == expected_context_id
            {
                confirmed.mark_selected(skin_id);
                publish_snapshot(app, self, confirmed).await;
            }
        }
        Ok(result)
    }

    pub async fn apply_random(
        &self,
        app: &AppHandle,
        expected_context_id: Option<&str>,
    ) -> Result<ApplyResult, String> {
        let snapshot = self.snapshot().await;
        if expected_context_id.is_some() && snapshot.context_id.as_deref() != expected_context_id {
            return Err("SESSION_CHANGED: 英雄或选人会话已经变化".to_string());
        }
        let candidates: Vec<i64> = snapshot
            .skins
            .iter()
            .filter(|skin| {
                skin.available
                    && Some(skin.id) != snapshot.selected_skin_id
                    && !skin.selected
                    && !skin.is_base
                    && !skin.is_chroma
            })
            .map(|skin| skin.id)
            .collect();
        let skin_id = candidates
            .choose(&mut rand::thread_rng())
            .copied()
            .ok_or_else(|| "NO_RANDOM_CANDIDATE: 没有可随机的其他普通皮肤".to_string())?;
        drop(snapshot);
        self.apply_skin(app, skin_id, expected_context_id).await
    }

    pub async fn augment_catalog(&self) -> Option<serde_json::Value> {
        self.client().await?.get_augment_catalog().await.ok()
    }

    pub async fn image_data_url(&self, path: &str) -> Result<String, String> {
        if let Some(cached) = self.image_cache.read().await.get(path).cloned() {
            return Ok(cached);
        }
        let client = self
            .client()
            .await
            .ok_or_else(|| "尚未连接到英雄联盟客户端".to_string())?;
        let data_url = client.get_image_data_url(path).await?;
        let mut cache = self.image_cache.write().await;
        if cache.len() >= 512 {
            cache.clear();
        }
        cache.insert(path.to_string(), data_url.clone());
        Ok(data_url)
    }
}

pub fn start_monitor(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            let state = app.state::<RuntimeState>();
            let client = match state.client().await {
                Some(client) => client,
                None => {
                    // Automatic discovery and retries stay in the background. Keep the
                    // last disconnected snapshot visible until a client responds.
                    let discovered =
                        tauri::async_runtime::spawn_blocking(discovery::discover).await;
                    match discovered {
                        Ok(Ok(credentials)) => match LcuClient::new(credentials) {
                            Ok(client) => {
                                let client = Arc::new(client);
                                state.set_client(Some(client.clone())).await;
                                client
                            }
                            Err(error) => {
                                publish_snapshot(
                                    &app,
                                    &state,
                                    AppSnapshot::disconnected(Some(&error.to_string())),
                                )
                                .await;
                                tokio::time::sleep(Duration::from_secs(2)).await;
                                continue;
                            }
                        },
                        _ => {
                            publish_snapshot(
                                &app,
                                &state,
                                AppSnapshot::disconnected(Some("league-client-not-found")),
                            )
                            .await;
                            tokio::time::sleep(Duration::from_secs(2)).await;
                            continue;
                        }
                    }
                }
            };

            match client.get_snapshot().await {
                Ok(snapshot) => {
                    let active = snapshot.active;
                    let phase = snapshot.phase.clone();
                    publish_snapshot(&app, &state, snapshot).await;
                    state.process_automation(&app, &client, &phase).await;
                    let poll_interval = if state.ws_connected.load(Ordering::Relaxed) {
                        // WebSocket drives instant updates; keep a calm reconcile timer as fallback.
                        if phase == "ReadyCheck" {
                            Duration::from_millis(250)
                        } else {
                            Duration::from_millis(1200)
                        }
                    } else if active || phase == "ReadyCheck" {
                        Duration::from_millis(180)
                    } else {
                        Duration::from_millis(650)
                    };
                    tokio::select! {
                        _ = state.ws_wake.notified() => {}
                        _ = tokio::time::sleep(poll_interval) => {}
                    }
                }
                Err(error) => {
                    state.set_client(None).await;
                    publish_snapshot(
                        &app,
                        &state,
                        AppSnapshot::disconnected(Some(&error.to_string())),
                    )
                    .await;
                    tokio::time::sleep(Duration::from_millis(900)).await;
                }
            }
        }
    });
}

async fn publish_snapshot(app: &AppHandle, state: &RuntimeState, mut next: AppSnapshot) {
    let mut current = state.snapshot.write().await;
    if current.same_content(&next) {
        return;
    }
    let was_active = current.active;
    let prev_context_id = current.context_id.clone();
    let phase_changed = current.phase != next.phase;
    let context_changed = current.context_id != next.context_id;
    next.revision = current.revision.saturating_add(1);
    *current = next.clone();
    drop(current);
    if phase_changed || context_changed {
        state.session_epoch.fetch_add(1, Ordering::Relaxed);
    }
    if context_changed {
        state.image_cache.write().await.clear();
    }

    let _ = app.emit("snapshot-changed", &next);
    if should_auto_popup_companion(
        was_active,
        next.active,
        prev_context_id.as_deref(),
        next.context_id.as_deref(),
    ) {
        if state.auto_popup_companion() {
            show_companion_window(app, false, Some("skin"), None);
        }
    } else if !next.active && was_active {
        hide_companion_window(app);
    }
}

fn session_fingerprint_from_context(context_id: Option<&str>) -> Option<&str> {
    let raw = context_id?.trim();
    let prefix = raw.split(':').next()?.trim();
    if prefix.is_empty() {
        None
    } else {
        Some(prefix)
    }
}

fn should_auto_popup_companion(
    was_active: bool,
    is_active: bool,
    prev_context_id: Option<&str>,
    next_context_id: Option<&str>,
) -> bool {
    if !is_active {
        return false;
    }
    if !was_active {
        return true;
    }
    match (
        session_fingerprint_from_context(prev_context_id),
        session_fingerprint_from_context(next_context_id),
    ) {
        (Some(prev), Some(next)) => prev != next,
        _ => false,
    }
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct CompanionNavigatePayload {
    tab: Option<String>,
    hero_id: Option<u32>,
}

pub fn show_companion_window(
    app: &AppHandle,
    focus: bool,
    tab: Option<&str>,
    hero_id: Option<u32>,
) {
    if tab.is_some() || hero_id.is_some() {
        if let Some(window) = app.get_webview_window("companion") {
            let _ = window.emit(
                "companion-navigate",
                CompanionNavigatePayload {
                    tab: tab.map(str::to_string),
                    hero_id,
                },
            );
        }
    }

    let always_on_top = app
        .try_state::<RuntimeState>()
        .map(|s| s.companion_always_on_top())
        .unwrap_or(true);
    let app_handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = app_handle.get_webview_window("companion") {
            let _ = window.unminimize();
            position_companion_near_client(&window);
            let _ = window.set_always_on_top(always_on_top);
            let _ = window.show();
            bring_companion_to_front(&window, always_on_top, focus);
            if focus {
                let _ = window.set_focus();
            }
        }
    });
}

pub fn hide_companion_window(app: &AppHandle) {
    let app_handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = app_handle.get_webview_window("companion") {
            let _ = window.hide();
        }
    });
}

#[cfg(windows)]
fn bring_companion_to_front(window: &tauri::WebviewWindow, always_on_top: bool, focus: bool) {
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_TOP, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SWP_SHOWWINDOW,
    };

    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let z = if always_on_top {
        HWND_TOPMOST
    } else {
        HWND_TOP
    };
    let flags = if focus {
        SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW
    } else {
        SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW | SWP_NOACTIVATE
    };
    unsafe {
        let _ = SetWindowPos(hwnd, Some(z), 0, 0, 0, 0, flags);
    }
}

#[cfg(not(windows))]
fn bring_companion_to_front(_window: &tauri::WebviewWindow, _always_on_top: bool, _focus: bool) {}

#[cfg(windows)]
fn find_visible_league_client_rect() -> Option<windows::Win32::Foundation::RECT> {
    use windows::{
        core::BOOL,
        Win32::{
            Foundation::{HWND, LPARAM, RECT},
            UI::WindowsAndMessaging::{
                EnumWindows, GetClassNameW, GetWindowRect, GetWindowTextW, IsIconic,
                IsWindowVisible,
            },
        },
    };

    struct SearchState {
        best_rect: Option<RECT>,
        best_area: i64,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return BOOL(1);
        }

        let mut class_buf = [0u16; 64];
        let class_len = GetClassNameW(hwnd, &mut class_buf);
        let class_name = if class_len > 0 {
            String::from_utf16_lossy(&class_buf[..class_len as usize])
        } else {
            String::new()
        };

        let mut matched = class_name.eq_ignore_ascii_case("RCLIENT");
        if !matched {
            let mut title_buf = [0u16; 128];
            let title_len = GetWindowTextW(hwnd, &mut title_buf);
            if title_len > 0 {
                let title = String::from_utf16_lossy(&title_buf[..title_len as usize]);
                matched = title == "League of Legends" || title == "英雄联盟";
            }
        }

        if matched {
            let mut rect = RECT::default();
            if GetWindowRect(hwnd, &mut rect).is_ok() {
                let w = (rect.right - rect.left) as i64;
                let h = (rect.bottom - rect.top) as i64;
                if w >= 400 && h >= 300 {
                    let area = w * h;
                    let state = &mut *(lparam.0 as *mut SearchState);
                    if area > state.best_area {
                        state.best_area = area;
                        state.best_rect = Some(rect);
                    }
                }
            }
        }
        BOOL(1)
    }

    let mut state = SearchState {
        best_rect: None,
        best_area: 0,
    };
    unsafe {
        let _ = EnumWindows(Some(enum_proc), LPARAM((&mut state as *mut SearchState) as isize));
    }
    state.best_rect
}

#[cfg(windows)]
fn position_companion_near_client(window: &tauri::WebviewWindow) {
    use windows::Win32::{
        Foundation::RECT,
        UI::WindowsAndMessaging::{
            GetSystemMetrics, GetWindowRect, SetWindowPos, SystemParametersInfoW,
            SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
            SPI_GETWORKAREA, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
        },
    };

    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let mut comp_rect = RECT::default();
    if unsafe { GetWindowRect(hwnd, &mut comp_rect) }.is_err() {
        return;
    }
    let comp_w = (comp_rect.right - comp_rect.left).max(360);
    let comp_h = (comp_rect.bottom - comp_rect.top).max(520);

    let mut primary_work = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1040,
    };
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&mut primary_work as *mut RECT).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }

    let mut bounds = primary_work;
    let gap = 12;
    let (mut x, mut y) = (
        bounds.right - comp_w - 18,
        bounds.top + ((bounds.bottom - bounds.top - comp_h) / 2).max(16),
    );

    if let Some(client_rect) = find_visible_league_client_rect() {
        let client_cx = (client_rect.left + client_rect.right) / 2;
        let client_cy = (client_rect.top + client_rect.bottom) / 2;
        let on_primary = client_cx >= primary_work.left
            && client_cx <= primary_work.right
            && client_cy >= primary_work.top
            && client_cy <= primary_work.bottom;
        if !on_primary {
            let v_left = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
            let v_top = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
            let v_w = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN) };
            let v_h = unsafe { GetSystemMetrics(SM_CYVIRTUALSCREEN) };
            if v_w > 0 && v_h > 0 {
                bounds = RECT {
                    left: v_left,
                    top: v_top,
                    right: v_left + v_w,
                    bottom: v_top + v_h,
                };
            }
        }

        let right_x = client_rect.right + gap;
        let left_x = client_rect.left - comp_w - gap;
        if right_x + comp_w <= bounds.right {
            x = right_x;
        } else if left_x >= bounds.left {
            x = left_x;
        } else {
            x = bounds.right - comp_w - 14;
        }
        y = client_rect.top;
    }

    let max_x = (bounds.right - comp_w).max(bounds.left);
    let max_y = (bounds.bottom - comp_h).max(bounds.top);
    x = x.clamp(bounds.left, max_x);
    y = y.clamp(bounds.top, max_y);

    unsafe {
        let _ = SetWindowPos(
            hwnd,
            None,
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

#[cfg(not(windows))]
fn position_companion_near_client(_window: &tauri::WebviewWindow) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::ConnectionState;

    #[tokio::test]
    async fn startup_does_not_publish_a_connecting_state() {
        let state = RuntimeState::new();
        let snapshot = state.snapshot().await;

        assert_eq!(snapshot.connection, ConnectionState::Disconnected);
        assert!(!snapshot.active);
        assert!(!snapshot.write_enabled);
    }

    #[tokio::test]
    async fn reconnect_preserves_the_failed_state_until_a_client_responds() {
        let state = RuntimeState::new();
        let failed = AppSnapshot::disconnected(Some("league-client-not-found"));
        *state.snapshot.write().await = failed.clone();

        state.reconnect().await;

        assert!(state.snapshot().await.same_content(&failed));
    }

    #[test]
    fn auto_popup_triggers_on_entry_and_new_session_but_not_same_session_champ_change() {
        assert!(should_auto_popup_companion(
            false,
            true,
            None,
            Some("sess-a:67"),
        ));
        assert!(!should_auto_popup_companion(
            true,
            true,
            Some("sess-a:67"),
            Some("sess-a:145"),
        ));
        assert!(should_auto_popup_companion(
            true,
            true,
            Some("sess-a:67"),
            Some("sess-b:67"),
        ));
        assert!(!should_auto_popup_companion(
            true,
            false,
            Some("sess-a:67"),
            None,
        ));
    }
}

use crate::{
    discovery::Credentials,
    models::{now_ms, AppSnapshot, ApplyResult, BenchChampion, BenchState, ConnectionState, Skin},
};
use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::{Method, StatusCode};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, time::Duration};
use thiserror::Error;
use tokio::time::{sleep_until, Instant};

const GAMEFLOW_PHASE_ENDPOINT: &str = "/lol-gameflow/v1/gameflow-phase";
const CHAMP_SELECT_SESSION_ENDPOINT: &str = "/lol-champ-select/v1/session";
const SKIN_CAROUSEL_ENDPOINT: &str = "/lol-champ-select/v1/skin-carousel-skins";
const SKIN_SELECTOR_INFO_ENDPOINT: &str = "/lol-champ-select/v1/skin-selector-info";
const PICKABLE_SKIN_IDS_ENDPOINT: &str = "/lol-champ-select/v1/pickable-skin-ids";
const MY_SELECTION_ENDPOINT: &str = "/lol-champ-select/v1/session/my-selection";
const READY_CHECK_ENDPOINT: &str = "/lol-matchmaking/v1/ready-check";
const ACCEPT_READY_CHECK_ENDPOINT: &str = "/lol-matchmaking/v1/ready-check/accept";
const MAX_IMAGE_BYTES: usize = 12 * 1024 * 1024;
const IMAGE_REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
const APPLY_DEADLINE_MS: u64 = 950;

#[derive(Debug, Error)]
pub enum LcuError {
    #[error("LCU request failed with HTTP {status}: {endpoint}")]
    Http {
        endpoint: String,
        status: u16,
    },
    #[error("Could not communicate with the local League client")]
    Network,
    #[error("LCU returned an unsupported response: {0}")]
    Protocol(String),
}

impl LcuError {
    fn is_not_found(&self) -> bool {
        matches!(self, Self::Http { status: 404, .. })
    }

    fn is_definitive_rejection(&self) -> bool {
        matches!(self, Self::Http { status, .. }
            if (400..500).contains(status) && !matches!(status, 408 | 409 | 425 | 429))
    }

    fn status_code(&self) -> Option<u16> {
        match self {
            Self::Http { status, .. } => Some(*status),
            _ => None,
        }
    }
}

#[derive(Clone)]
pub struct LcuClient {
    credentials: Credentials,
    http: reqwest::Client,
}

pub struct ReadyCheck {
    pub state: String,
    pub player_response: String,
}

impl LcuClient {
    pub fn new(credentials: Credentials) -> Result<Self, LcuError> {
        let http = reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .connect_timeout(Duration::from_millis(500))
            .timeout(Duration::from_millis(900))
            .pool_idle_timeout(Duration::from_secs(30))
            .pool_max_idle_per_host(8)
            .build()
            .map_err(|_| LcuError::Network)?;
        Ok(Self { credentials, http })
    }

    fn url(&self, endpoint: &str) -> Result<String, LcuError> {
        if !endpoint.starts_with('/') || endpoint.contains("://") {
            return Err(LcuError::Protocol("invalid endpoint".to_string()));
        }
        Ok(format!(
            "{}://127.0.0.1:{}{}",
            self.credentials.protocol, self.credentials.port, endpoint
        ))
    }

    async fn request_json(
        &self,
        method: Method,
        endpoint: &str,
        body: Option<&Value>,
    ) -> Result<Value, LcuError> {
        self.request_json_with_timeout(method, endpoint, body, Duration::from_millis(900))
            .await
    }

    async fn request_json_with_timeout(
        &self,
        method: Method,
        endpoint: &str,
        body: Option<&Value>,
        timeout: Duration,
    ) -> Result<Value, LcuError> {
        let mut request = self
            .http
            .request(method, self.url(endpoint)?)
            .basic_auth("riot", Some(&self.credentials.token))
            .header("Accept", "application/json")
            .header("User-Agent", "lol-skin-assistant-m1")
            .timeout(timeout);
        if let Some(body) = body {
            request = request.json(body);
        }

        let response = request.send().await.map_err(|_| LcuError::Network)?;
        let status = response.status();
        if !status.is_success() {
            return Err(LcuError::Http {
                endpoint: endpoint.to_string(),
                status: status.as_u16(),
            });
        }
        let bytes = response.bytes().await.map_err(|_| LcuError::Network)?;
        if bytes.is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_slice(&bytes)
            .map_err(|_| LcuError::Protocol(format!("malformed JSON from {endpoint}")))
    }

    pub(crate) async fn profile_json(&self, endpoint: &str) -> Result<Value, LcuError> {
        // History and inventory reads can take longer than a champion-select update.
        self.request_json_with_timeout(Method::GET, endpoint, None, Duration::from_secs(6))
            .await
    }

    pub(crate) async fn post_json_slow(
        &self,
        endpoint: &str,
        body: &Value,
    ) -> Result<Value, LcuError> {
        self.request_json_with_timeout(Method::POST, endpoint, Some(body), Duration::from_secs(5))
            .await
    }

    pub(crate) async fn optional_slow_json(&self, endpoint: &str) -> Result<Option<Value>, LcuError> {
        match self.profile_json(endpoint).await {
            Ok(value) => Ok(Some(value)),
            Err(error) if error.is_not_found() => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub async fn get_champ_select_session(&self) -> Result<Option<Value>, LcuError> {
        self.optional_slow_json(CHAMP_SELECT_SESSION_ENDPOINT).await
    }

    pub async fn get_gameflow_session(&self) -> Result<Option<Value>, LcuError> {
        self.optional_slow_json("/lol-gameflow/v1/session").await
    }

    pub async fn get_lobby(&self) -> Result<Option<Value>, LcuError> {
        self.optional_slow_json("/lol-lobby/v2/lobby").await
    }

    pub async fn get_champ_select_chat_id(&self) -> Result<Option<String>, LcuError> {
        if let Some(session) = self.get_champ_select_session().await? {
            if let Some(id) = session
                .pointer("/chatDetails/multiUserChatId")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                return Ok(Some(id.to_string()));
            }
        }
        if let Some(Value::Array(convs)) = self.optional_slow_json("/lol-chat/v1/conversations").await? {
            for conv in convs {
                if conv.get("type").and_then(Value::as_str) == Some("championSelect") {
                    if let Some(id) = conv.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                        return Ok(Some(id.to_string()));
                    }
                }
            }
        }
        Ok(None)
    }

    pub async fn send_chat_message(&self, conversation_id: &str, message: &str) -> Result<(), LcuError> {
        if conversation_id.is_empty()
            || conversation_id.contains('/')
            || conversation_id.contains("..")
            || conversation_id.contains('?')
        {
            return Err(LcuError::Protocol("invalid conversation id".to_string()));
        }
        let endpoint = format!("/lol-chat/v1/conversations/{conversation_id}/messages");
        self.post_json_slow(
            &endpoint,
            &json!({
                "body": message,
                "type": "chat"
            }),
        )
        .await
        .map(|_| ())
    }

    async fn optional_json(&self, endpoint: &str) -> Result<Option<Value>, LcuError> {
        match self.request_json(Method::GET, endpoint, None).await {
            Ok(value) => Ok(Some(value)),
            Err(error) if error.is_not_found() => Ok(None),
            Err(error) => Err(error),
        }
    }

    async fn optional_champ_select_session(&self) -> Result<Option<Value>, LcuError> {
        match self
            .request_json_with_timeout(
                Method::GET,
                CHAMP_SELECT_SESSION_ENDPOINT,
                None,
                Duration::from_millis(2500),
            )
            .await
        {
            Ok(Value::Null) => Ok(None),
            Ok(value) => Ok(Some(value)),
            Err(error) if error.is_not_found() => Ok(None),
            Err(LcuError::Http { .. }) => Ok(None),
            Err(error) => Err(error),
        }
    }

    async fn best_effort_json(&self, endpoint: &str) -> Option<Value> {
        match self
            .request_json_with_timeout(Method::GET, endpoint, None, Duration::from_millis(1800))
            .await
        {
            Ok(Value::Null) | Err(_) => None,
            Ok(value) => Some(value),
        }
    }

    pub fn credentials(&self) -> Credentials {
        self.credentials.clone()
    }

    pub async fn restart_ux(&self) -> Result<(), LcuError> {
        self.request_json(Method::POST, "/riotclient/kill-and-restart-ux", None)
            .await
            .map(|_| ())
    }

    pub async fn kill_ux(&self) -> Result<(), LcuError> {
        self.request_json(Method::POST, "/riotclient/kill-ux", None)
            .await
            .map(|_| ())
    }

    pub async fn quit_client(&self) -> Result<(), LcuError> {
        self.request_json(Method::POST, "/process-control/v1/process/quit", None)
            .await
            .map(|_| ())
    }

    pub async fn cancel_matchmaking(&self) -> Result<(), LcuError> {
        self.request_json(Method::DELETE, "/lol-lobby/v2/lobby/matchmaking/search", None)
            .await
            .map(|_| ())
    }

    pub async fn decline_ready_check(&self) -> Result<(), LcuError> {
        self.request_json(Method::POST, "/lol-matchmaking/v1/ready-check/decline", Some(&json!({})))
            .await
            .map(|_| ())
    }

    pub async fn play_again(&self) -> Result<(), LcuError> {
        self.request_json(Method::POST, "/lol-lobby/v2/play-again", None)
            .await
            .map(|_| ())
    }

    pub async fn leave_lobby(&self) -> Result<(), LcuError> {
        self.request_json(Method::DELETE, "/lol-lobby/v2/lobby", None)
            .await
            .map(|_| ())
    }

    pub async fn champ_select_action(
        &self,
        action_id: i64,
        champion_id: i64,
        completed: Option<bool>,
    ) -> Result<(), LcuError> {
        let mut payload = json!({ "championId": champion_id });
        if let Some(done) = completed {
            payload["completed"] = json!(done);
        }
        let endpoint = format!("/lol-champ-select/v1/session/actions/{action_id}");
        self.request_json(Method::PATCH, &endpoint, Some(&payload))
            .await
            .map(|_| ())
    }

    pub async fn bench_swap(&self, champion_id: i64) -> Result<(), LcuError> {
        let endpoint = format!("/lol-champ-select/v1/session/bench/swap/{champion_id}");
        self.request_json(Method::POST, &endpoint, None)
            .await
            .map(|_| ())
    }

    pub async fn reroll_champion(&self) -> Result<(), LcuError> {
        self.request_json(
            Method::POST,
            "/lol-champ-select/v1/session/my-selection/reroll",
            None,
        )
        .await
        .map(|_| ())
    }

    pub async fn get_subset_champion_list(&self) -> Result<Vec<i64>, LcuError> {
        let Some(Value::Array(items)) = self
            .optional_json("/lol-lobby-team-builder/champ-select/v1/subset-champion-list")
            .await?
        else {
            return Ok(Vec::new());
        };
        Ok(items.iter().filter_map(id_value).filter(|id| *id > 0).collect())
    }

    pub async fn bench_swap_or_pick(&self, champion_id: i64) -> Result<(), String> {
        if champion_id <= 0 {
            return Err("无效的英雄 ID".to_string());
        }
        let session = self
            .optional_json(CHAMP_SELECT_SESSION_ENDPOINT)
            .await
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "当前不在英雄选择阶段".to_string())?;
        let timer_phase = session
            .pointer("/timer/phase")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let local_cell = id_at(&session, "localPlayerCellId").unwrap_or(-1);
        let current_champ = local_player(&session)
            .and_then(|m| id_at(m, "championId"))
            .unwrap_or(0);

        if timer_phase == "BAN_PICK" && current_champ <= 0 {
            let pick_action_id = session
                .get("actions")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_array)
                .flatten()
                .find(|a| {
                    a.get("type").and_then(Value::as_str) == Some("pick")
                        && a.get("completed").and_then(Value::as_bool) != Some(true)
                        && id_at(a, "actorCellId") == Some(local_cell)
                })
                .and_then(|a| id_at(a, "id"));
            if let Some(action_id) = pick_action_id {
                return self
                    .champ_select_action(action_id, champion_id, Some(true))
                    .await
                    .map_err(|_| "选择英雄失败".to_string());
            }
        }
        self.bench_swap(champion_id)
            .await
            .map_err(|_| "抢英雄失败，可能已被队友换走或暂不可选".to_string())
    }

    pub async fn bench_reroll(&self, grab_back: bool) -> Result<(), String> {
        let prev_champ = if grab_back {
            self.optional_json(CHAMP_SELECT_SESSION_ENDPOINT)
                .await
                .ok()
                .flatten()
                .and_then(|session| {
                    local_player(&session)
                        .and_then(|m| id_at(m, "championId"))
                        .filter(|id| *id > 0)
                })
        } else {
            None
        };
        self.reroll_champion()
            .await
            .map_err(|_| "重随失败，请确认还有剩余骰子".to_string())?;
        if let Some(prev_id) = prev_champ {
            tokio::time::sleep(Duration::from_millis(35)).await;
            if self.bench_swap(prev_id).await.is_err() {
                tokio::time::sleep(Duration::from_millis(65)).await;
                let _ = self.bench_swap(prev_id).await;
            }
        }
        Ok(())
    }

    pub async fn respond_champion_swap(&self, trade_id: i64, accept: bool) -> Result<(), LcuError> {
        let verb = if accept { "accept" } else { "decline" };
        let endpoint = format!("/lol-champ-select/v1/session/champion-swaps/{trade_id}/{verb}");
        self.request_json(Method::POST, &endpoint, None)
            .await
            .map(|_| ())
    }

    pub async fn get_pickable_champion_ids(&self) -> Result<Vec<i64>, LcuError> {
        let Some(Value::Array(items)) = self
            .optional_json("/lol-champ-select/v1/pickable-champion-ids")
            .await?
        else {
            return Ok(Vec::new());
        };
        Ok(items.iter().filter_map(id_value).collect())
    }

    pub async fn get_bannable_champion_ids(&self) -> Result<Vec<i64>, LcuError> {
        let Some(Value::Array(items)) = self
            .optional_json("/lol-champ-select/v1/bannable-champion-ids")
            .await?
        else {
            return Ok(Vec::new());
        };
        Ok(items.iter().filter_map(id_value).collect())
    }

    pub async fn get_honor_ballot(&self) -> Result<Option<Value>, LcuError> {
        self.optional_json("/lol-honor-v2/v1/ballot/").await
    }

    pub async fn honor_player(
        &self,
        game_id: u64,
        category: &str,
        summoner_id: u64,
        puuid: &str,
    ) -> Result<(), LcuError> {
        self.request_json(
            Method::POST,
            "/lol-honor-v2/v1/honor-player/",
            Some(&json!({
                "gameId": game_id,
                "honorCategory": category,
                "summonerId": summoner_id,
                "puuid": puuid
            })),
        )
        .await
        .map(|_| ())
    }

    pub async fn start_matchmaking(&self) -> Result<(), LcuError> {
        self.request_json(Method::POST, "/lol-lobby/v2/lobby/matchmaking/search", None)
            .await
            .map(|_| ())
    }

    pub async fn reconnect_game(&self) -> Result<(), LcuError> {
        self.request_json(Method::POST, "/lol-gameflow/v1/reconnect", None)
            .await
            .map(|_| ())
    }

    pub async fn get_received_invitations(&self) -> Result<Vec<Value>, LcuError> {
        let Some(Value::Array(items)) = self
            .optional_json("/lol-lobby/v2/received-invitations")
            .await?
        else {
            return Ok(Vec::new());
        };
        Ok(items)
    }

    pub async fn respond_invitation(
        &self,
        invitation_id: &str,
        accept: bool,
    ) -> Result<(), LcuError> {
        if invitation_id.is_empty()
            || invitation_id.contains('/')
            || invitation_id.contains("..")
        {
            return Err(LcuError::Protocol("invalid invitation id".to_string()));
        }
        let verb = if accept { "accept" } else { "decline" };
        let endpoint = format!("/lol-lobby/v2/received-invitations/{invitation_id}/{verb}");
        self.request_json(Method::POST, &endpoint, None)
            .await
            .map(|_| ())
    }

    pub async fn get_champion_summary(&self) -> Result<Vec<(i64, String)>, LcuError> {
        let val = self
            .profile_json("/lol-game-data/assets/v1/champion-summary.json")
            .await?;
        let mut items: Vec<(i64, String)> = val
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| {
                let id = id_at(c, "id").filter(|id| *id > 0)?;
                let name = string_at(c, "name")?;
                Some((id, name))
            })
            .collect();
        items.sort_by_key(|(id, _)| *id);
        Ok(items)
    }

    pub async fn set_summoner_spells(&self, spell1_id: i64, spell2_id: i64) -> Result<(), LcuError> {
        self.request_json(
            Method::PATCH,
            MY_SELECTION_ENDPOINT,
            Some(&json!({ "spell1Id": spell1_id, "spell2Id": spell2_id })),
        )
        .await
        .map(|_| ())
    }

    pub async fn get_my_selection(&self) -> Result<Option<Value>, LcuError> {
        self.optional_json(MY_SELECTION_ENDPOINT).await
    }

    pub async fn get_current_perk_page(&self) -> Result<Option<Value>, LcuError> {
        self.optional_json("/lol-perks/v1/currentpage").await
    }

    pub async fn get_perk_pages(&self) -> Result<Vec<Value>, LcuError> {
        let Some(Value::Array(items)) = self.optional_json("/lol-perks/v1/pages").await? else {
            return Ok(Vec::new());
        };
        Ok(items)
    }

    pub async fn get_perk_inventory(&self) -> Result<Option<Value>, LcuError> {
        self.optional_json("/lol-perks/v1/inventory").await
    }

    pub async fn apply_perk_page(
        &self,
        name: &str,
        primary_style_id: i64,
        sub_style_id: i64,
        selected_perk_ids: &[i64],
    ) -> Result<(), LcuError> {
        let pages = self.get_perk_pages().await?;
        let existing_id = pages
            .iter()
            .find(|p| {
                p.get("isEditable").and_then(Value::as_bool) == Some(true)
                    && p.get("name")
                        .and_then(Value::as_str)
                        .is_some_and(|n| n.starts_with("[峡印]"))
            })
            .or_else(|| {
                pages
                    .iter()
                    .find(|p| p.get("isEditable").and_then(Value::as_bool) == Some(true))
            })
            .and_then(|p| id_at(p, "id"));

        let page_id = if let Some(id) = existing_id {
            id
        } else {
            let can_add = self
                .get_perk_inventory()
                .await
                .ok()
                .flatten()
                .and_then(|inv| inv.get("canAddCustomPage").and_then(Value::as_bool))
                .unwrap_or(false);
            if !can_add {
                return Err(LcuError::Protocol("no editable perk page available".to_string()));
            }
            let created = self
                .request_json(
                    Method::POST,
                    "/lol-perks/v1/pages/",
                    Some(&json!({
                        "name": name,
                        "isEditable": true,
                        "primaryStyleId": primary_style_id.to_string()
                    })),
                )
                .await?;
            id_at(&created, "id")
                .ok_or_else(|| LcuError::Protocol("created perk page missing id".to_string()))?
        };

        let endpoint = format!("/lol-perks/v1/pages/{page_id}");
        self.request_json(
            Method::PUT,
            &endpoint,
            Some(&json!({
                "id": page_id,
                "name": name,
                "isTemporary": false,
                "isRecommendationOverride": false,
                "primaryStyleId": primary_style_id,
                "subStyleId": sub_style_id,
                "selectedPerkIds": selected_perk_ids
            })),
        )
        .await?;
        self.request_json(Method::PUT, "/lol-perks/v1/currentpage", Some(&json!(page_id)))
            .await
            .map(|_| ())
    }

    pub async fn get_recommended_perk_page(
        &self,
        champion_id: i64,
        map_id: i64,
    ) -> Result<Option<Value>, LcuError> {
        let endpoint = format!(
            "/lol-perks/v1/recommended-pages/champion/{champion_id}/position/NONE/map/{map_id}"
        );
        let Some(Value::Array(pages)) = self.optional_slow_json(&endpoint).await? else {
            return Ok(None);
        };
        Ok(pages.into_iter().next())
    }

    pub(crate) async fn put_json_slow(&self, endpoint: &str, body: &Value) -> Result<Value, LcuError> {
        self.request_json_with_timeout(Method::PUT, endpoint, Some(body), Duration::from_secs(5))
            .await
    }

    pub(crate) async fn delete_slow(&self, endpoint: &str) -> Result<Value, LcuError> {
        self.request_json_with_timeout(Method::DELETE, endpoint, None, Duration::from_secs(5))
            .await
    }

    pub async fn get_phase(&self) -> Result<String, LcuError> {
        let phase = self
            .request_json(Method::GET, GAMEFLOW_PHASE_ENDPOINT, None)
            .await?;
        phase
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| LcuError::Protocol("gameflow phase was not a string".to_string()))
    }

    pub async fn get_ready_check(&self) -> Result<Option<ReadyCheck>, LcuError> {
        let Some(value) = self.optional_json(READY_CHECK_ENDPOINT).await? else { return Ok(None); };
        let state = value.get("state").and_then(Value::as_str)
            .ok_or_else(|| LcuError::Protocol("ready-check state missing".to_string()))?;
        let response = value.get("playerResponse").and_then(Value::as_str)
            .ok_or_else(|| LcuError::Protocol("ready-check playerResponse missing".to_string()))?;
        Ok(Some(ReadyCheck { state: state.to_string(), player_response: response.to_string() }))
    }

    pub async fn accept_ready_check(&self) -> Result<(), LcuError> {
        self.request_json(Method::POST, ACCEPT_READY_CHECK_ENDPOINT, Some(&json!({}))).await?;
        Ok(())
    }

    pub async fn get_snapshot(&self) -> Result<AppSnapshot, LcuError> {
        let phase = self.get_phase().await?;
        if phase != "ChampSelect" {
            return Ok(AppSnapshot::inactive(phase));
        }

        let (session, carousel, selector, pickable, my_selection) = tokio::join!(
            self.optional_champ_select_session(),
            self.best_effort_json(SKIN_CAROUSEL_ENDPOINT),
            self.best_effort_json(SKIN_SELECTOR_INFO_ENDPOINT),
            self.best_effort_json(PICKABLE_SKIN_IDS_ENDPOINT),
            self.best_effort_json(MY_SELECTION_ENDPOINT),
        );
        let Some(session) = session? else {
            return Ok(AppSnapshot::inactive(phase));
        };

        let bench_enabled = bool_at(&session, "benchEnabled");
        let (pickable_champs, subset_champs) = if bench_enabled {
            let timer_phase = session
                .pointer("/timer/phase")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let (p, s) = tokio::join!(
                self.get_pickable_champion_ids(),
                async {
                    if timer_phase == "BAN_PICK" {
                        self.get_subset_champion_list().await.unwrap_or_default()
                    } else {
                        Vec::new()
                    }
                }
            );
            (p.unwrap_or_default(), s)
        } else {
            (Vec::new(), Vec::new())
        };

        let mut snapshot = normalize_snapshot(
            phase,
            &session,
            carousel.as_ref(),
            selector.as_ref(),
            pickable.as_ref(),
            my_selection.as_ref(),
        )?;
        if bench_enabled {
            snapshot.bench = Some(normalize_bench_state(
                &session,
                snapshot.champion_id,
                &pickable_champs,
                &subset_champs,
            ));
        }
        Ok(snapshot)
    }

    pub async fn apply_skin(
        &self,
        skin_id: i64,
        expected_context_id: Option<&str>,
    ) -> Result<ApplyResult, String> {
        if skin_id < 0 {
            return Err("INVALID_SKIN_ID: 皮肤 ID 必须是非负整数".to_string());
        }

        let started = Instant::now();
        let deadline = started + Duration::from_millis(APPLY_DEADLINE_MS);
        let initial = self
            .get_snapshot();
        let initial = tokio::time::timeout_at(deadline, initial)
            .await
            .map_err(|_| "SNAPSHOT_UNAVAILABLE: LCU snapshot deadline exceeded".to_string())?
            .map_err(|error| format!("SNAPSHOT_UNAVAILABLE: {error}"))?;
        if !initial.active || initial.champion_id.is_none() {
            return Err("NOT_IN_CHAMP_SELECT: 当前不在可操作的英雄选择阶段".to_string());
        }
        if !initial.write_enabled {
            return Err(format!(
                "SKIN_SELECTION_DISABLED: {}",
                initial
                    .write_block_reason
                    .as_deref()
                    .unwrap_or("客户端暂不允许选择皮肤")
            ));
        }
        if let Some(expected) = expected_context_id {
            if initial.context_id.as_deref() != Some(expected) {
                return Err("SESSION_CHANGED: 英雄或选人会话已经变化".to_string());
            }
        }
        let target = initial.skins.iter().find(|skin| skin.id == skin_id);
        if !target.is_some_and(|skin| skin.available && !skin.is_chroma) {
            return Err("SKIN_NOT_AVAILABLE: 客户端未将这个普通皮肤标记为可用".to_string());
        }

        let send_result = tokio::time::timeout_at(
            deadline,
            self.request_json(
                Method::PATCH,
                MY_SELECTION_ENDPOINT,
                Some(&json!({ "selectedSkinId": skin_id })),
            ),
        )
        .await
        .unwrap_or(Err(LcuError::Network));
        let dispatch_ms = started.elapsed().as_millis() as u64;
        let definitive_rejection = send_result
            .as_ref()
            .err()
            .is_some_and(LcuError::is_definitive_rejection);
        let checkpoints: &[u64] = if definitive_rejection {
            &[0]
        } else {
            &[0, 35, 75, 125, 190, 280, 400, 550, 700, 850]
        };

        for checkpoint_ms in checkpoints {
            sleep_until(started + Duration::from_millis(*checkpoint_ms)).await;
            let confirmation = tokio::time::timeout_at(
                deadline,
                self.confirmation_context(),
            )
            .await;
            match confirmation {
                Err(_) => break,
                Ok(Err(_)) => {
                    // A read failure cannot justify sending the PATCH again.
                }
                Ok(Ok(confirmation)) => {
                    if confirmation.phase != "ChampSelect"
                        || confirmation.context_id != initial.context_id
                        || confirmation.champion_id != initial.champion_id
                    {
                        return Ok(ApplyResult {
                            status: "stale".to_string(),
                            skin_id,
                            champion_id: initial.champion_id,
                            reason: Some("selection-context-changed".to_string()),
                            dispatch_ms,
                            confirmation_ms: None,
                            total_ms: started.elapsed().as_millis() as u64,
                        });
                    }
                    if confirmation.selected_skin_id == Some(skin_id) {
                        let total_ms = started.elapsed().as_millis() as u64;
                        return Ok(ApplyResult {
                            status: "success".to_string(),
                            skin_id,
                            champion_id: initial.champion_id,
                            reason: None,
                            dispatch_ms,
                            confirmation_ms: Some(total_ms.saturating_sub(dispatch_ms)),
                            total_ms,
                        });
                    }
                }
            }
        }

        if let Err(error) = &send_result {
            if error.is_definitive_rejection() {
                return Ok(ApplyResult {
                    status: "failed".to_string(),
                    skin_id,
                    champion_id: initial.champion_id,
                    reason: Some(format!(
                        "http-{}",
                        error.status_code().unwrap_or_default()
                    )),
                    dispatch_ms,
                    confirmation_ms: None,
                    total_ms: started.elapsed().as_millis() as u64,
                });
            }
        }

        Ok(ApplyResult {
            status: "unknown".to_string(),
            skin_id,
            champion_id: initial.champion_id,
            reason: Some(if send_result.is_err() {
                "send-result-unknown".to_string()
            } else {
                "not-observed-within-deadline".to_string()
            }),
            dispatch_ms,
            confirmation_ms: None,
            total_ms: started.elapsed().as_millis() as u64,
        })
    }

    async fn confirmation_context(&self) -> Result<ConfirmationContext, LcuError> {
        let (phase, session, selector, my_selection) = tokio::try_join!(
            self.get_phase(),
            self.optional_json(CHAMP_SELECT_SESSION_ENDPOINT),
            self.optional_json(SKIN_SELECTOR_INFO_ENDPOINT),
            self.optional_json(MY_SELECTION_ENDPOINT),
        )?;
        if phase != "ChampSelect" {
            return Ok(ConfirmationContext {
                phase,
                context_id: None,
                champion_id: None,
                selected_skin_id: None,
            });
        }
        let Some(session) = session else {
            return Ok(ConfirmationContext {
                phase,
                context_id: None,
                champion_id: None,
                selected_skin_id: None,
            });
        };

        let local_player = local_player(&session);
        let champion_id = first_positive_id([
            selector.as_ref().and_then(|value| id_at(value, "championId")),
            selector
                .as_ref()
                .and_then(|value| id_at(value, "selectedChampionId")),
            local_player.and_then(|value| id_at(value, "championId")),
            local_player.and_then(|value| id_at(value, "championPickIntent")),
        ]);
        let selected_skin_id = first_non_negative_id([
            my_selection
                .as_ref()
                .and_then(|value| id_at(value, "selectedSkinId")),
            selector
                .as_ref()
                .and_then(|value| id_at(value, "selectedSkinId")),
            local_player.and_then(|value| id_at(value, "selectedSkinId")),
        ]);
        let fingerprint = session_fingerprint(&session);
        Ok(ConfirmationContext {
            phase,
            context_id: Some(format!(
                "{}:{}",
                fingerprint,
                champion_id
                    .map(|value| value.to_string())
                    .unwrap_or_else(|| "unknown".to_string())
            )),
            champion_id,
            selected_skin_id,
        })
    }

    pub async fn get_augment_catalog(&self) -> Result<Value, String> {
        self.request_json_with_timeout(
            Method::GET,
            "/lol-game-data/assets/v1/cherry-augments.json",
            None,
            Duration::from_secs(3),
        )
        .await
        .map_err(|error| error.to_string())
    }

    pub async fn get_image_data_url(&self, path: &str) -> Result<String, String> {
        if !path.starts_with("/lol-game-data/assets/")
            || path.contains("://")
            || path.contains("..")
        {
            return Err("不允许读取这个资源路径".to_string());
        }
        let response = self
            .http
            .get(self.url(path).map_err(|error| error.to_string())?)
            .basic_auth("riot", Some(&self.credentials.token))
            .header("Accept", "*/*")
            .timeout(IMAGE_REQUEST_TIMEOUT)
            .send()
            .await
            .map_err(|_| "无法从客户端读取皮肤图片".to_string())?;
        if response.status() != StatusCode::OK {
            return Err(format!("皮肤图片读取失败: HTTP {}", response.status()));
        }
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .filter(|value| value.starts_with("image/"))
            .map(str::to_string)
            .unwrap_or_else(|| {
                let extension = path
                    .rsplit_once('.')
                    .map(|(_, extension)| extension.to_ascii_lowercase());
                match extension.as_deref() {
                    Some("png") => "image/png",
                    Some("webp") => "image/webp",
                    Some("gif") => "image/gif",
                    Some("avif") => "image/avif",
                    _ => "image/jpeg",
                }
                .to_string()
            });
        let bytes = response
            .bytes()
            .await
            .map_err(|_| "皮肤图片读取中断".to_string())?;
        if bytes.len() > MAX_IMAGE_BYTES {
            return Err("皮肤图片超过大小限制".to_string());
        }
        Ok(format!("data:{content_type};base64,{}", STANDARD.encode(bytes)))
    }
}

struct ConfirmationContext {
    phase: String,
    context_id: Option<String>,
    champion_id: Option<i64>,
    selected_skin_id: Option<i64>,
}

fn normalize_snapshot(
    phase: String,
    session: &Value,
    carousel: Option<&Value>,
    selector: Option<&Value>,
    pickable: Option<&Value>,
    my_selection: Option<&Value>,
) -> Result<AppSnapshot, LcuError> {
    let local_player = local_player(session);
    let champion_id = first_positive_id([
        selector.and_then(|value| id_at(value, "championId")),
        selector.and_then(|value| id_at(value, "selectedChampionId")),
        local_player.and_then(|value| id_at(value, "championId")),
        local_player.and_then(|value| id_at(value, "championPickIntent")),
    ]);
    let selected_skin_id = first_non_negative_id([
        my_selection.and_then(|value| id_at(value, "selectedSkinId")),
        selector.and_then(|value| id_at(value, "selectedSkinId")),
        local_player.and_then(|value| id_at(value, "selectedSkinId")),
    ]);
    let champion_name = selector
        .and_then(|value| string_at(value, "championName"))
        .or_else(|| selector.and_then(|value| string_at(value, "selectedChampionName")))
        .or_else(|| local_player.and_then(|value| string_at(value, "championName")));
    let selector_disabled = selector.is_some_and(|value| bool_at(value, "skinSelectionDisabled"));
    let selector_hidden = selector
        .and_then(|value| value.get("showSkinSelector"))
        .and_then(Value::as_bool)
        == Some(false);
    let write_block_reason = if champion_id.is_none() {
        Some("champion-not-selected".to_string())
    } else if selector_disabled {
        Some("client-disabled-skin-selection".to_string())
    } else if selector_hidden {
        Some("skin-selector-hidden".to_string())
    } else {
        None
    };

    let pickable_ids = match pickable {
        Some(Value::Array(values)) => Some(
            values
                .iter()
                .filter_map(id_value)
                .collect::<std::collections::HashSet<_>>(),
        ),
        _ => None,
    };
    let mut skins = BTreeMap::new();
    if let Some(Value::Array(values)) = carousel {
        for raw in values {
            let Some(id) = first_non_negative_id([
                id_at(raw, "id"),
                id_at(raw, "skinId"),
                id_at(raw, "productId"),
            ]) else {
                continue;
            };
            let skin_champion_id = id_at(raw, "championId")
                .or_else(|| raw.get("champion").and_then(|value| id_at(value, "id")));
            if champion_id.is_some()
                && skin_champion_id.is_some()
                && skin_champion_id != champion_id
            {
                continue;
            }
            let resolved_champion_id = skin_champion_id.or(champion_id).unwrap_or_default();
            let is_base = bool_at(raw, "isBase") || id == resolved_champion_id * 1000;
            let locked = bool_at(raw, "disabled")
                || bool_at(raw, "isDisabled")
                || bool_at(raw, "isLocked");
            let explicitly_owned = bool_at(raw, "isOwned")
                || bool_at(raw, "owned")
                || nested_bool(raw, &["ownership", "owned"])
                || bool_at(raw, "isUnlocked")
                || bool_at(raw, "unlocked")
                || bool_at(raw, "isGrantedFromBoost")
                || bool_at(raw, "isRental")
                || nested_bool(raw, &["ownership", "rental", "rented"]);
            let availability = if locked {
                "locked"
            } else if is_base || selected_skin_id == Some(id) {
                "available"
            } else if pickable_ids.as_ref().is_some_and(|ids| !ids.is_empty()) {
                if pickable_ids.as_ref().is_some_and(|ids| ids.contains(&id)) {
                    "available"
                } else {
                    "locked"
                }
            } else if explicitly_owned {
                "available"
            } else {
                "unknown"
            };
            let tile_image_path = string_at(raw, "tilePath");
            let splash_image_path = string_at(raw, "uncenteredSplashPath")
                .or_else(|| string_at(raw, "splashPath"));
            skins.insert(
                id,
                Skin {
                    id,
                    champion_id: resolved_champion_id,
                    name: raw
                        .get("name")
                        .or_else(|| raw.get("displayName"))
                        .and_then(Value::as_str)
                        .map(str::to_string)
                        .unwrap_or_else(|| format!("皮肤 {id}")),
                    availability: availability.to_string(),
                    available: availability == "available",
                    selected: selected_skin_id == Some(id),
                    is_base,
                    is_chroma: bool_at(raw, "isChroma")
                        || raw.get("chromaPath").is_some_and(|value| !value.is_null()),
                    parent_skin_id: id_at(raw, "parentSkinId"),
                    tile_image_path,
                    splash_image_path,
                },
            );
        }
    }

    let fingerprint = session_fingerprint(session);
    Ok(AppSnapshot {
        connection: ConnectionState::Ready,
        phase,
        active: true,
        context_id: Some(format!(
            "{}:{}",
            fingerprint,
            champion_id
                .map(|value| value.to_string())
                .unwrap_or_else(|| "unknown".to_string())
        )),
        champion_id,
        champion_name,
        selected_skin_id,
        write_enabled: write_block_reason.is_none(),
        write_block_reason,
        skins: skins.into_values().collect(),
        bench: None,
        revision: 0,
        updated_at_ms: now_ms(),
    })
}

fn normalize_bench_state(
    session: &Value,
    current_champion_id: Option<i64>,
    pickable_champion_ids: &[i64],
    subset_champion_list: &[i64],
) -> BenchState {
    let timer_phase = session
        .pointer("/timer/phase")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let allow_subset = bool_at(session, "allowSubsetChampionPicks");
    let allow_rerolling = bool_at(session, "allowRerolling");
    let is_finalization = timer_phase == "FINALIZATION";
    let is_ban_pick = timer_phase == "BAN_PICK";
    let can_use = if allow_subset {
        is_finalization || is_ban_pick
    } else {
        is_finalization
    };

    let rerolls_remaining = if can_use {
        id_at(session, "rerollsRemaining")
            .unwrap_or(0)
            .clamp(0, 10) as u8
    } else {
        0
    };
    let show_reroll = rerolls_remaining > 0
        || (allow_rerolling && is_finalization && !allow_subset);

    let orig_bench: Vec<i64> = session
        .get("benchChampions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| id_at(item, "championId").filter(|id| *id > 0))
        .collect();

    let mut combined_ids: Vec<i64> = Vec::new();
    if is_ban_pick {
        for &cid in subset_champion_list {
            if cid > 0
                && Some(cid) != current_champion_id
                && !orig_bench.contains(&cid)
                && !combined_ids.contains(&cid)
            {
                combined_ids.push(cid);
            }
        }
    }
    for cid in orig_bench {
        if !combined_ids.contains(&cid) {
            combined_ids.push(cid);
        }
    }

    let pickable_set: std::collections::HashSet<i64> =
        pickable_champion_ids.iter().copied().collect();
    let subset_set: std::collections::HashSet<i64> =
        subset_champion_list.iter().copied().collect();

    let champions = combined_ids
        .into_iter()
        .map(|cid| {
            let can_play = pickable_set.is_empty() || pickable_set.contains(&cid);
            let waiting_on_finalization = is_ban_pick && !subset_set.is_empty() && !subset_set.contains(&cid);
            BenchChampion {
                champion_id: cid,
                swappable: can_use && can_play && !waiting_on_finalization,
            }
        })
        .collect();

    BenchState {
        enabled: true,
        can_use,
        phase: timer_phase,
        rerolls_remaining,
        show_reroll,
        champions,
    }
}

fn local_player(session: &Value) -> Option<&Value> {
    let cell_id = id_at(session, "localPlayerCellId")?;
    session
        .get("myTeam")?
        .as_array()?
        .iter()
        .find(|member| id_at(member, "cellId") == Some(cell_id))
}

fn session_fingerprint(session: &Value) -> String {
    let local_cell = id_at(session, "localPlayerCellId").unwrap_or(-1);
    let stable = ["gameId", "gameSessionId", "id"]
        .into_iter()
        .find_map(|key| session.get(key).filter(|value| !value.is_null()))
        .map(Value::to_string)
        .or_else(|| {
            session
                .get("chatDetails")
                .and_then(|value| value.get("multiUserChatId"))
                .map(Value::to_string)
        })
        .unwrap_or_else(|| format!("cell:{local_cell}"));
    let digest = Sha256::digest(stable.as_bytes());
    let hex = format!("{:x}", digest);
    hex.chars().take(16).collect()
}

fn id_value(value: &Value) -> Option<i64> {
    value
        .as_i64()
        .or_else(|| value.as_u64().and_then(|number| i64::try_from(number).ok()))
        .or_else(|| value.as_str().and_then(|text| text.parse::<i64>().ok()))
        .filter(|number| *number >= 0)
}

fn id_at(value: &Value, key: &str) -> Option<i64> {
    value.get(key).and_then(id_value)
}

fn string_at(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

fn first_positive_id<const N: usize>(values: [Option<i64>; N]) -> Option<i64> {
    values.into_iter().flatten().find(|value| *value > 0)
}

fn first_non_negative_id<const N: usize>(values: [Option<i64>; N]) -> Option<i64> {
    values.into_iter().flatten().find(|value| *value >= 0)
}

fn bool_at(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool) == Some(true)
}

fn nested_bool(value: &Value, path: &[&str]) -> bool {
    path.iter()
        .try_fold(value, |current, key| current.get(*key))
        .and_then(Value::as_bool)
        == Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skin_assets_keep_tile_and_prefer_uncentered_splash() {
        let snapshot = normalize_snapshot(
            "ChampSelect".to_string(),
            &json!({
                "gameId": "game-1",
                "localPlayerCellId": 1,
                "myTeam": [{ "cellId": 1, "championId": 67 }]
            }),
            Some(&json!([
                {
                    "id": 67064,
                    "championId": 67,
                    "tilePath": "/skins/vayne/tile.png",
                    "splashPath": "/skins/vayne/splash.jpg",
                    "uncenteredSplashPath": "/skins/vayne/uncentered.jpg"
                },
                {
                    "id": 67065,
                    "championId": 67,
                    "splashPath": "/skins/vayne/alternate.jpg"
                }
            ])),
            Some(&json!({ "championId": 67, "showSkinSelector": true })),
            Some(&json!([67064, 67065])),
            None,
        )
        .expect("snapshot");

        let skin = snapshot
            .skins
            .iter()
            .find(|skin| skin.id == 67064)
            .expect("skin with both asset types");
        assert_eq!(skin.tile_image_path.as_deref(), Some("/skins/vayne/tile.png"));
        assert_eq!(
            skin.splash_image_path.as_deref(),
            Some("/skins/vayne/uncentered.jpg")
        );

        let fallback_skin = snapshot
            .skins
            .iter()
            .find(|skin| skin.id == 67065)
            .expect("skin with splash fallback");
        assert_eq!(
            fallback_skin.splash_image_path.as_deref(),
            Some("/skins/vayne/alternate.jpg")
        );
    }

    #[test]
    fn base_skin_stays_available_when_pickable_ids_omit_it() {
        let snapshot = normalize_snapshot(
            "ChampSelect".to_string(),
            &json!({
                "gameId": "game-1",
                "localPlayerCellId": 3,
                "myTeam": [{ "cellId": 3, "championId": 67, "selectedSkinId": 67064 }]
            }),
            Some(&json!([
                { "id": 67000, "championId": 67, "name": "Vayne" },
                { "id": 67064, "championId": 67, "name": "Owned", "isOwned": true }
            ])),
            Some(&json!({
                "championId": 67,
                "selectedSkinId": 67064,
                "showSkinSelector": true,
                "skinSelectionDisabled": false
            })),
            Some(&json!([67064])),
            Some(&json!({ "selectedSkinId": 67064 })),
        )
        .expect("snapshot");

        let base = snapshot
            .skins
            .iter()
            .find(|skin| skin.id == 67000)
            .expect("base skin");
        assert!(base.is_base);
        assert!(base.available);
    }

    #[test]
    fn chromas_are_identified_for_m1_filtering() {
        let snapshot = normalize_snapshot(
            "ChampSelect".to_string(),
            &json!({
                "gameId": "game-1",
                "localPlayerCellId": 1,
                "myTeam": [{ "cellId": 1, "championId": 67 }]
            }),
            Some(&json!([{ "id": 67099, "championId": 67, "isChroma": true }])),
            Some(&json!({ "championId": 67, "showSkinSelector": true })),
            Some(&json!([67099])),
            None,
        )
        .expect("snapshot");
        assert!(snapshot.skins[0].is_chroma);
    }

    #[test]
    fn bench_state_combines_subset_and_marks_unpickable_champions() {
        let session = json!({
            "benchEnabled": true,
            "allowSubsetChampionPicks": true,
            "allowRerolling": false,
            "rerollsRemaining": 1,
            "timer": { "phase": "BAN_PICK" },
            "benchChampions": [{ "championId": 81 }, { "championId": 103 }]
        });
        let bench = normalize_bench_state(&session, Some(67), &[22, 81], &[22, 67]);
        assert!(bench.enabled);
        assert!(bench.can_use);
        assert!(bench.show_reroll);
        assert_eq!(bench.rerolls_remaining, 1);
        assert_eq!(bench.champions.len(), 3);
        assert_eq!(bench.champions[0], BenchChampion { champion_id: 22, swappable: true });
        assert_eq!(bench.champions[1], BenchChampion { champion_id: 81, swappable: false });
        assert_eq!(bench.champions[2], BenchChampion { champion_id: 103, swappable: false });
    }

    #[test]
    fn normalize_snapshot_survives_null_or_missing_skin_endpoints() {
        let snapshot = normalize_snapshot(
            "ChampSelect".to_string(),
            &json!({
                "gameId": "game-2",
                "localPlayerCellId": 1,
                "myTeam": [{ "cellId": 1, "championId": 67 }]
            }),
            None,
            None,
            Some(&Value::Null),
            None,
        )
        .expect("snapshot should remain active even when skin endpoints degrade");
        assert!(snapshot.active);
        assert_eq!(snapshot.champion_id, Some(67));
        assert!(snapshot.skins.is_empty());
    }
}

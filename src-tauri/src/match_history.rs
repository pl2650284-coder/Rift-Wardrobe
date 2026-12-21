use crate::{
    db::{EncounteredGame, SavedPlayer},
    lcu::LcuClient,
};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SummonerOverview {
    pub puuid: String,
    pub summoner_id: u64,
    pub game_name: String,
    pub tag_line: String,
    pub level: u64,
    pub icon_path: Option<String>,
    pub privacy: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RankedEntry {
    pub queue_type: String,
    pub queue_label: String,
    pub tier: String,
    pub division: String,
    pub ranked: bool,
    pub points: u64,
    pub wins: u64,
    pub losses: u64,
    pub win_rate: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampionMasteryItem {
    pub champion_id: u64,
    pub champion_name: String,
    pub level: u64,
    pub points: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerMatchSummary {
    pub id: String,
    pub game_id: u64,
    pub champion_id: u64,
    pub champion: String,
    pub result: String,
    pub mode: String,
    pub queue_id: u64,
    pub role: Option<String>,
    pub champ_level: u64,
    pub kills: u64,
    pub deaths: u64,
    pub assists: u64,
    pub cs: u64,
    pub gold: u64,
    pub damage: u64,
    pub duration_seconds: u64,
    pub played_at_ms: u64,
    pub items: Vec<u64>,
    pub trinket: u64,
    pub spell1_id: u64,
    pub spell2_id: u64,
    pub largest_multi_kill: u64,
    pub first_blood: bool,
    pub augments: Vec<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerRecentStats {
    pub sample_size: usize,
    pub wins: usize,
    pub losses: usize,
    pub win_rate: Option<u64>,
    pub avg_kda: Option<f64>,
    pub avg_kills: f64,
    pub avg_deaths: f64,
    pub avg_assists: f64,
    pub streak: i32,
    pub score: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerDetail {
    pub self_puuid: String,
    pub summoner: SummonerOverview,
    pub ranks: Vec<RankedEntry>,
    pub matches: Vec<PlayerMatchSummary>,
    pub mastery: Vec<ChampionMasteryItem>,
    pub stats: PlayerRecentStats,
    pub saved: Option<SavedPlayer>,
    pub encountered: Vec<EncounteredGame>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchParticipant {
    pub puuid: String,
    pub game_name: String,
    pub tag_line: String,
    pub team_id: u64,
    pub champion_id: u64,
    pub champion_name: String,
    pub champ_level: u64,
    pub kills: u64,
    pub deaths: u64,
    pub assists: u64,
    pub cs: u64,
    pub gold: u64,
    pub gold_spent: u64,
    pub damage: u64,
    pub physical_damage: u64,
    pub magic_damage: u64,
    pub true_damage: u64,
    pub damage_taken: u64,
    pub damage_mitigated: u64,
    pub total_heal: u64,
    pub turret_damage: u64,
    pub objective_damage: u64,
    pub vision_score: u64,
    pub wards_placed: u64,
    pub wards_killed: u64,
    pub control_wards: u64,
    pub cc_time: u64,
    pub double_kills: u64,
    pub triple_kills: u64,
    pub quadra_kills: u64,
    pub penta_kills: u64,
    pub largest_multi_kill: u64,
    pub largest_killing_spree: u64,
    pub largest_crit: u64,
    pub first_blood: bool,
    pub win: bool,
    pub items: Vec<u64>,
    pub trinket: u64,
    pub spell1_id: u64,
    pub spell2_id: u64,
    pub perk_primary_id: u64,
    pub perk_sub_style: u64,
    pub augments: Vec<u64>,
    pub role: Option<String>,
    pub is_self: bool,
    pub kill_participation: u64,
    pub damage_share: u64,
    pub score: u64,
    pub mvp: bool,
    pub svp: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchDetailTeam {
    pub team_id: u64,
    pub win: bool,
    pub kills: u64,
    pub deaths: u64,
    pub assists: u64,
    pub total_damage: u64,
    pub total_gold: u64,
    pub tower_kills: u64,
    pub inhibitor_kills: u64,
    pub dragon_kills: u64,
    pub baron_kills: u64,
    pub rift_herald_kills: u64,
    pub horde_kills: u64,
    pub first_blood: bool,
    pub first_tower: bool,
    pub first_dragon: bool,
    pub first_baron: bool,
    pub first_inhibitor: bool,
    pub bans: Vec<u64>,
    pub players: Vec<MatchParticipant>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchDetail {
    pub game_id: u64,
    pub mode: String,
    pub queue_id: u64,
    pub map_id: u64,
    pub game_version: String,
    pub ended_in_surrender: bool,
    pub ended_in_early_surrender: bool,
    pub duration_seconds: u64,
    pub played_at_ms: u64,
    pub teams: Vec<MatchDetailTeam>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelinePoint {
    pub minute: u64,
    pub blue_gold: u64,
    pub red_gold: u64,
    pub gold_diff: i64,
    pub blue_kills: u64,
    pub red_kills: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineKeyEvent {
    pub timestamp_ms: u64,
    pub minute: u64,
    pub kind: String,
    pub team_id: u64,
    pub title: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTimeline {
    pub game_id: u64,
    pub frames: Vec<TimelinePoint>,
    pub events: Vec<TimelineKeyEvent>,
    pub peak_blue_lead: i64,
    pub peak_red_lead: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAssetEntry {
    pub name: String,
    pub icon_path: String,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAssetMaps {
    pub items: HashMap<u64, GameAssetEntry>,
    pub spells: HashMap<u64, GameAssetEntry>,
    pub perks: HashMap<u64, GameAssetEntry>,
    pub augments: HashMap<u64, GameAssetEntry>,
}

pub(crate) fn is_valid_puuid(value: &str) -> bool {
    !value.is_empty()
        && value != "00000000-0000-0000-0000-000000000000"
        && value.len() <= 96
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

pub(crate) fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|item| !item.is_empty())
}

pub(crate) fn number(value: &Value, key: &str) -> Option<u64> {
    value.get(key).and_then(|item| {
        item.as_u64()
            .or_else(|| item.as_i64().and_then(|n| u64::try_from(n).ok()))
            .or_else(|| item.as_str().and_then(|s| s.parse::<u64>().ok()))
    })
}

pub(crate) fn parse_summoner_overview(value: &Value) -> Option<SummonerOverview> {
    let puuid = text(value, "puuid").filter(|p| is_valid_puuid(p))?.to_string();
    let game_name = text(value, "gameName")
        .or_else(|| text(value, "displayName"))
        .or_else(|| text(value, "internalName"))
        .unwrap_or("未知召唤师")
        .to_string();
    let tag_line = text(value, "tagLine").unwrap_or_default().to_string();
    let icon_path = number(value, "profileIconId")
        .filter(|id| *id > 0)
        .map(|id| format!("/lol-game-data/assets/v1/profile-icons/{id}.jpg"));
    Some(SummonerOverview {
        puuid,
        summoner_id: number(value, "summonerId").unwrap_or_default(),
        game_name,
        tag_line,
        level: number(value, "summonerLevel").unwrap_or_default(),
        icon_path,
        privacy: text(value, "privacy").unwrap_or("PUBLIC").to_string(),
    })
}

pub(crate) fn tier_label(tier: &str) -> String {
    match tier {
        "IRON" => "黑铁",
        "BRONZE" => "青铜",
        "SILVER" => "白银",
        "GOLD" => "黄金",
        "PLATINUM" => "铂金",
        "EMERALD" => "翡翠",
        "DIAMOND" => "钻石",
        "MASTER" => "大师",
        "GRANDMASTER" => "宗师",
        "CHALLENGER" => "王者",
        "NONE" | "UNRANKED" | "" => "未定级",
        other => other,
    }
    .to_string()
}

pub(crate) fn parse_ranked_entries(ranked: &Value) -> Vec<RankedEntry> {
    let queue_specs = [
        ("RANKED_SOLO_5x5", "单双排"),
        ("RANKED_FLEX_SR", "灵活排位"),
        ("CHERRY", "斗魂竞技场"),
    ];
    let mut entries = Vec::new();
    for (queue_type, queue_label) in queue_specs {
        let queue = ranked
            .get("queueMap")
            .and_then(|map| map.get(queue_type))
            .filter(|q| q.is_object())
            .or_else(|| {
                ranked
                    .get("queues")
                    .and_then(Value::as_array)
                    .and_then(|list| {
                        list.iter()
                            .find(|q| text(q, "queueType") == Some(queue_type))
                    })
            });
        let Some(queue) = queue else {
            continue;
        };
        let tier_raw = text(queue, "tier").unwrap_or("NONE");
        let is_ranked = !matches!(tier_raw, "NONE" | "UNRANKED" | "");
        let division = if matches!(
            tier_raw,
            "MASTER" | "GRANDMASTER" | "CHALLENGER" | "NONE" | "UNRANKED" | ""
        ) {
            ""
        } else {
            text(queue, "division").unwrap_or_default()
        };
        let wins = number(queue, "wins").unwrap_or_default();
        let losses = number(queue, "losses").unwrap_or_default();
        let win_rate = (wins + losses > 0)
            .then(|| ((wins as f64 / (wins + losses) as f64) * 100.0).round() as u64);
        if queue_type == "CHERRY" && !is_ranked && wins + losses == 0 {
            continue;
        }
        entries.push(RankedEntry {
            queue_type: queue_type.to_string(),
            queue_label: queue_label.to_string(),
            tier: tier_label(tier_raw),
            division: division.to_string(),
            ranked: is_ranked,
            points: number(queue, "leaguePoints").unwrap_or_default(),
            wins,
            losses,
            win_rate,
        });
    }
    entries
}

pub(crate) fn champion_name_map(summary: Option<&Value>) -> HashMap<u64, String> {
    summary
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| Some((number(item, "id")?, text(item, "name")?.to_string())))
        .collect()
}

pub(crate) fn queue_name_map(queues: Option<&Value>) -> HashMap<u64, String> {
    queues
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| Some((number(item, "id")?, text(item, "name")?.to_string())))
        .collect()
}

pub(crate) fn mode_label(game: &Value, queues: &HashMap<u64, String>) -> String {
    if let Some(qid) = number(game, "queueId") {
        if let Some(name) = queues.get(&qid) {
            return name.clone();
        }
        match qid {
            420 => return "单双排位".to_string(),
            440 => return "灵活排位".to_string(),
            430 | 400 | 490 => return "匹配模式".to_string(),
            450 => return "极地大乱斗".to_string(),
            2400 => return "海克斯大乱斗".to_string(),
            1700 => return "斗魂竞技场".to_string(),
            _ => {}
        }
    }
    match text(game, "gameMode") {
        Some("CLASSIC") => "召唤师峡谷",
        Some("ARAM") => "极地大乱斗",
        Some("KIWI") => "海克斯大乱斗",
        Some("CHERRY") => "斗魂竞技场",
        Some(other) => other,
        None => "未知模式",
    }
    .to_string()
}

pub(crate) fn extract_history_games(history: &Value) -> &[Value] {
    history
        .pointer("/games/games")
        .and_then(Value::as_array)
        .or_else(|| history.get("games").and_then(Value::as_array))
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

pub(crate) fn parse_player_matches(
    games: &[Value],
    target_puuid: &str,
    champion_names: &HashMap<u64, String>,
    queues: &HashMap<u64, String>,
) -> Vec<PlayerMatchSummary> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for game in games {
        let Some(game_id) = number(game, "gameId") else {
            continue;
        };
        if !seen.insert(game_id) {
            continue;
        }
        let duration = number(game, "gameDuration").unwrap_or_default();
        if duration == 0 {
            continue;
        }
        let Some(identities) = game.get("participantIdentities").and_then(Value::as_array) else {
            continue;
        };
        let Some(participants) = game.get("participants").and_then(Value::as_array) else {
            continue;
        };
        let participant_id = identities
            .iter()
            .find(|ident| {
                ident
                    .get("player")
                    .and_then(|p| text(p, "puuid"))
                    .is_some_and(|p| p == target_puuid)
            })
            .and_then(|ident| number(ident, "participantId"));
        let participant = participant_id
            .and_then(|pid| {
                participants
                    .iter()
                    .find(|p| number(p, "participantId") == Some(pid))
            })
            .or_else(|| (participants.len() == 1).then(|| &participants[0]));
        let Some(participant) = participant else {
            continue;
        };
        let Some(stats) = participant.get("stats") else {
            continue;
        };
        let won = stats.get("win").and_then(Value::as_bool).unwrap_or(false);
        let early_surrender = stats
            .get("gameEndedInEarlySurrender")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let result = if duration < 300 && early_surrender {
            "remake"
        } else if won {
            "win"
        } else {
            "loss"
        };
        let champion_id = number(participant, "championId").unwrap_or_default();
        let champion = champion_names
            .get(&champion_id)
            .cloned()
            .unwrap_or_else(|| format!("英雄 {champion_id}"));
        let items = (0..=5)
            .map(|idx| number(stats, &format!("item{idx}")).unwrap_or_default())
            .filter(|id| *id > 0)
            .collect();
        let trinket = number(stats, "item6").unwrap_or_default();
        let augments = (1..=6)
            .map(|idx| number(stats, &format!("playerAugment{idx}")).unwrap_or_default())
            .filter(|id| *id > 0)
            .collect();
        let role = text(participant, "teamPosition")
            .or_else(|| text(participant, "individualPosition"))
            .and_then(|pos| match pos {
                "TOP" => Some("上路"),
                "JUNGLE" => Some("打野"),
                "MIDDLE" => Some("中路"),
                "BOTTOM" => Some("下路"),
                "UTILITY" => Some("辅助"),
                _ => None,
            })
            .map(str::to_string);
        let platform = text(game, "platformId").unwrap_or_default();
        out.push(PlayerMatchSummary {
            id: format!("{platform}:{game_id}"),
            game_id,
            champion_id,
            champion,
            result: result.to_string(),
            mode: mode_label(game, queues),
            queue_id: number(game, "queueId").unwrap_or_default(),
            role,
            champ_level: number(stats, "champLevel").unwrap_or_default(),
            kills: number(stats, "kills").unwrap_or_default(),
            deaths: number(stats, "deaths").unwrap_or_default(),
            assists: number(stats, "assists").unwrap_or_default(),
            cs: number(stats, "totalMinionsKilled").unwrap_or_default()
                + number(stats, "neutralMinionsKilled").unwrap_or_default(),
            gold: number(stats, "goldEarned").unwrap_or_default(),
            damage: number(stats, "totalDamageDealtToChampions").unwrap_or_default(),
            duration_seconds: duration,
            played_at_ms: number(game, "gameCreation").unwrap_or_default(),
            items,
            trinket,
            spell1_id: number(participant, "spell1Id").unwrap_or_default(),
            spell2_id: number(participant, "spell2Id").unwrap_or_default(),
            largest_multi_kill: number(stats, "largestMultiKill").unwrap_or_default(),
            first_blood: stats
                .get("firstBloodKill")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            augments,
        });
    }
    out.sort_by_key(|m| std::cmp::Reverse(m.played_at_ms));
    out
}

pub(crate) fn compute_recent_stats(matches: &[PlayerMatchSummary]) -> PlayerRecentStats {
    let valid: Vec<&PlayerMatchSummary> = matches
        .iter()
        .filter(|m| m.result != "remake")
        .collect();
    if valid.is_empty() {
        return PlayerRecentStats {
            sample_size: 0,
            wins: 0,
            losses: 0,
            win_rate: None,
            avg_kda: None,
            avg_kills: 0.0,
            avg_deaths: 0.0,
            avg_assists: 0.0,
            streak: 0,
            score: None,
        };
    }
    let sample_size = valid.len();
    let wins = valid.iter().filter(|m| m.result == "win").count();
    let losses = sample_size - wins;
    let win_rate = ((wins as f64 / sample_size as f64) * 100.0).round() as u64;

    let total_k: u64 = valid.iter().map(|m| m.kills).sum();
    let total_d: u64 = valid.iter().map(|m| m.deaths).sum();
    let total_a: u64 = valid.iter().map(|m| m.assists).sum();
    let avg_kills = (total_k as f64 / sample_size as f64 * 10.0).round() / 10.0;
    let avg_deaths = (total_d as f64 / sample_size as f64 * 10.0).round() / 10.0;
    let avg_assists = (total_a as f64 / sample_size as f64 * 10.0).round() / 10.0;

    let kda_raw = (total_k + total_a) as f64 / total_d.max(1) as f64;
    let avg_kda = (kda_raw * 10.0).round() / 10.0;

    // Streak from newest game
    let first_win = valid[0].result == "win";
    let mut streak_count = 0i32;
    for m in &valid {
        if (m.result == "win") == first_win {
            streak_count += 1;
        } else {
            break;
        }
    }
    let streak = if first_win { streak_count } else { -streak_count };

    // Composite 0..100 performance score (win rate + KDA + streak momentum)
    let wr_part = (wins as f64 / sample_size as f64) * 52.0;
    let kda_part = (kda_raw.min(6.0) / 6.0) * 42.0;
    let streak_part = (streak.clamp(-5, 5) as f64) * 1.2;
    let score = (wr_part + kda_part + streak_part).clamp(20.0, 99.0).round() as u64;

    PlayerRecentStats {
        sample_size,
        wins,
        losses,
        win_rate: Some(win_rate),
        avg_kda: Some(avg_kda),
        avg_kills,
        avg_deaths,
        avg_assists,
        streak,
        score: Some(score),
    }
}

pub(crate) fn parse_mastery(
    value: Option<&Value>,
    champion_names: &HashMap<u64, String>,
) -> Vec<ChampionMasteryItem> {
    let mut items: Vec<ChampionMasteryItem> = value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let champion_id = number(item, "championId").filter(|id| *id > 0)?;
            Some(ChampionMasteryItem {
                champion_id,
                champion_name: champion_names
                    .get(&champion_id)
                    .cloned()
                    .unwrap_or_else(|| format!("英雄 {champion_id}")),
                level: number(item, "championLevel").unwrap_or_default(),
                points: number(item, "championPoints").unwrap_or_default(),
            })
        })
        .collect();
    items.sort_by_key(|m| std::cmp::Reverse(m.points));
    items.truncate(8);
    items
}

pub(crate) fn parse_match_detail(
    game: &Value,
    self_puuid: &str,
    champion_names: &HashMap<u64, String>,
    queues: &HashMap<u64, String>,
) -> Result<MatchDetail, String> {
    let game_id = number(game, "gameId").ok_or_else(|| "对局数据缺少 gameId".to_string())?;
    let identities: HashMap<u64, &Value> = game
        .get("participantIdentities")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| Some((number(item, "participantId")?, item.get("player")?)))
        .collect();

    let raw_teams: HashMap<u64, &Value> = game
        .get("teams")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|t| Some((number(t, "teamId")?, t)))
        .collect();

    let mut ended_in_surrender = false;
    let mut ended_in_early_surrender = false;
    let mut team_players: HashMap<u64, Vec<MatchParticipant>> = HashMap::new();
    for p in game
        .get("participants")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let pid = number(p, "participantId").unwrap_or_default();
        let player = identities.get(&pid).copied();
        let puuid = player
            .and_then(|v| text(v, "puuid"))
            .unwrap_or_default()
            .to_string();
        let game_name = player
            .and_then(|v| text(v, "gameName").or_else(|| text(v, "summonerName")))
            .unwrap_or("未知玩家")
            .to_string();
        let tag_line = player
            .and_then(|v| text(v, "tagLine"))
            .unwrap_or_default()
            .to_string();
        let team_id = number(p, "teamId").unwrap_or(100);
        let champion_id = number(p, "championId").unwrap_or_default();
        let champion_name = champion_names
            .get(&champion_id)
            .cloned()
            .unwrap_or_else(|| format!("英雄 {champion_id}"));
        let stats = p.get("stats").unwrap_or(&Value::Null);
        if stats
            .get("gameEndedInSurrender")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            ended_in_surrender = true;
        }
        if stats
            .get("gameEndedInEarlySurrender")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            ended_in_early_surrender = true;
        }
        let items = (0..=5)
            .map(|idx| number(stats, &format!("item{idx}")).unwrap_or_default())
            .filter(|id| *id > 0)
            .collect();
        let trinket = number(stats, "item6").unwrap_or_default();
        let augments = (1..=6)
            .map(|idx| number(stats, &format!("playerAugment{idx}")).unwrap_or_default())
            .filter(|id| *id > 0)
            .collect();
        let role = text(p, "teamPosition")
            .or_else(|| text(p, "individualPosition"))
            .and_then(|pos| match pos {
                "TOP" => Some("上路"),
                "JUNGLE" => Some("打野"),
                "MIDDLE" => Some("中路"),
                "BOTTOM" => Some("下路"),
                "UTILITY" => Some("辅助"),
                _ => None,
            })
            .map(str::to_string);
        let participant = MatchParticipant {
            is_self: !self_puuid.is_empty() && puuid == self_puuid,
            puuid,
            game_name,
            tag_line,
            team_id,
            champion_id,
            champion_name,
            champ_level: number(stats, "champLevel").unwrap_or_default(),
            kills: number(stats, "kills").unwrap_or_default(),
            deaths: number(stats, "deaths").unwrap_or_default(),
            assists: number(stats, "assists").unwrap_or_default(),
            cs: number(stats, "totalMinionsKilled").unwrap_or_default()
                + number(stats, "neutralMinionsKilled").unwrap_or_default(),
            gold: number(stats, "goldEarned").unwrap_or_default(),
            gold_spent: number(stats, "goldSpent").unwrap_or_default(),
            damage: number(stats, "totalDamageDealtToChampions").unwrap_or_default(),
            physical_damage: number(stats, "physicalDamageDealtToChampions").unwrap_or_default(),
            magic_damage: number(stats, "magicDamageDealtToChampions").unwrap_or_default(),
            true_damage: number(stats, "trueDamageDealtToChampions").unwrap_or_default(),
            damage_taken: number(stats, "totalDamageTaken").unwrap_or_default(),
            damage_mitigated: number(stats, "damageSelfMitigated").unwrap_or_default(),
            total_heal: number(stats, "totalHeal").unwrap_or_default(),
            turret_damage: number(stats, "damageDealtToTurrets").unwrap_or_default(),
            objective_damage: number(stats, "damageDealtToObjectives").unwrap_or_default(),
            vision_score: number(stats, "visionScore").unwrap_or_default(),
            wards_placed: number(stats, "wardsPlaced").unwrap_or_default(),
            wards_killed: number(stats, "wardsKilled").unwrap_or_default(),
            control_wards: number(stats, "visionWardsBoughtInGame").unwrap_or_default(),
            cc_time: number(stats, "timeCCingOthers").unwrap_or_default(),
            double_kills: number(stats, "doubleKills").unwrap_or_default(),
            triple_kills: number(stats, "tripleKills").unwrap_or_default(),
            quadra_kills: number(stats, "quadraKills").unwrap_or_default(),
            penta_kills: number(stats, "pentaKills").unwrap_or_default(),
            largest_multi_kill: number(stats, "largestMultiKill").unwrap_or_default(),
            largest_killing_spree: number(stats, "largestKillingSpree").unwrap_or_default(),
            largest_crit: number(stats, "largestCriticalStrike").unwrap_or_default(),
            first_blood: stats
                .get("firstBloodKill")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            win: stats.get("win").and_then(Value::as_bool).unwrap_or(false),
            items,
            trinket,
            spell1_id: number(p, "spell1Id").unwrap_or_default(),
            spell2_id: number(p, "spell2Id").unwrap_or_default(),
            perk_primary_id: number(stats, "perk0").unwrap_or_default(),
            perk_sub_style: number(stats, "perkSubStyle").unwrap_or_default(),
            augments,
            role,
            kill_participation: 0,
            damage_share: 0,
            score: 0,
            mvp: false,
            svp: false,
        };
        team_players.entry(team_id).or_default().push(participant);
    }

    let duration_seconds = number(game, "gameDuration").unwrap_or_default();
    let duration_mins = (duration_seconds as f64 / 60.0).max(1.0);
    let mut team_ids: Vec<u64> = team_players.keys().copied().collect();
    team_ids.sort_unstable();
    let teams = team_ids
        .into_iter()
        .map(|team_id| {
            let mut players = team_players.remove(&team_id).unwrap_or_default();
            let raw_team = raw_teams.get(&team_id).copied();
            let win = raw_team
                .and_then(|t| text(t, "win"))
                .map(|w| w.eq_ignore_ascii_case("Win"))
                .unwrap_or_else(|| players.first().is_some_and(|p| p.win));
            let kills: u64 = players.iter().map(|p| p.kills).sum();
            let deaths: u64 = players.iter().map(|p| p.deaths).sum();
            let assists: u64 = players.iter().map(|p| p.assists).sum();
            let total_damage: u64 = players.iter().map(|p| p.damage).sum();
            let total_gold: u64 = players.iter().map(|p| p.gold).sum();

            // Compute KP%, damage share%, performance score, and MVP/SVP
            let mut best_idx: Option<usize> = None;
            let mut best_score = 0u64;
            for (idx, p) in players.iter_mut().enumerate() {
                p.kill_participation = if kills > 0 {
                    (((p.kills + p.assists) as f64 / kills as f64) * 100.0)
                        .round()
                        .min(100.0) as u64
                } else {
                    0
                };
                p.damage_share = if total_damage > 0 {
                    ((p.damage as f64 / total_damage as f64) * 100.0)
                        .round()
                        .min(100.0) as u64
                } else {
                    0
                };
                let kda = (p.kills + p.assists) as f64 / p.deaths.max(1) as f64;
                let kp_part = (p.kill_participation as f64 / 100.0) * 26.0;
                let dmg_part = (p.damage_share as f64 / 35.0).min(1.0) * 24.0;
                let kda_part = (kda.min(7.0) / 7.0) * 32.0;
                let gold_part = ((p.gold as f64 / duration_mins) / 550.0).min(1.0) * 10.0;
                let vision_part = ((p.vision_score as f64 / duration_mins) / 1.5).min(1.0) * 8.0;
                p.score = (kp_part + dmg_part + kda_part + gold_part + vision_part)
                    .clamp(15.0, 99.0)
                    .round() as u64;
                if p.score > best_score {
                    best_score = p.score;
                    best_idx = Some(idx);
                }
            }
            if players.len() >= 2 {
                if let Some(idx) = best_idx {
                    if win {
                        players[idx].mvp = true;
                    } else {
                        players[idx].svp = true;
                    }
                }
            }

            let team_flag = |key: &str| {
                raw_team
                    .and_then(|t| t.get(key))
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
            };
            let bans: Vec<u64> = raw_team
                .and_then(|t| t.get("bans"))
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|b| number(b, "championId").filter(|id| *id > 0))
                .collect();

            MatchDetailTeam {
                team_id,
                win,
                kills,
                deaths,
                assists,
                total_damage,
                total_gold,
                tower_kills: raw_team.and_then(|t| number(t, "towerKills")).unwrap_or_default(),
                inhibitor_kills: raw_team.and_then(|t| number(t, "inhibitorKills")).unwrap_or_default(),
                dragon_kills: raw_team.and_then(|t| number(t, "dragonKills")).unwrap_or_default(),
                baron_kills: raw_team.and_then(|t| number(t, "baronKills")).unwrap_or_default(),
                rift_herald_kills: raw_team.and_then(|t| number(t, "riftHeraldKills")).unwrap_or_default(),
                horde_kills: raw_team.and_then(|t| number(t, "hordeKills")).unwrap_or_default(),
                first_blood: team_flag("firstBlood"),
                first_tower: team_flag("firstTower"),
                first_dragon: team_flag("firstDragon") || team_flag("firstDargon"),
                first_baron: team_flag("firstBaron"),
                first_inhibitor: team_flag("firstInhibitor"),
                bans,
                players,
            }
        })
        .collect();

    Ok(MatchDetail {
        game_id,
        mode: mode_label(game, queues),
        queue_id: number(game, "queueId").unwrap_or_default(),
        map_id: number(game, "mapId").unwrap_or_default(),
        game_version: text(game, "gameVersion")
            .map(|v| {
                let parts: Vec<&str> = v.split('.').take(2).collect();
                parts.join(".")
            })
            .unwrap_or_default(),
        ended_in_surrender,
        ended_in_early_surrender,
        duration_seconds,
        played_at_ms: number(game, "gameCreation").unwrap_or_default(),
        teams,
    })
}

pub(crate) fn parse_match_timeline(game_id: u64, raw: &Value) -> MatchTimeline {
    let mut frames = Vec::new();
    let mut events = Vec::new();
    let mut blue_kills_total = 0u64;
    let mut red_kills_total = 0u64;
    let mut first_blood_seen = false;
    let mut peak_blue_lead = 0i64;
    let mut peak_red_lead = 0i64;

    for frame in raw
        .get("frames")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let ts = number(frame, "timestamp").unwrap_or_default();
        let minute = (ts + 30_000) / 60_000;

        for ev in frame
            .get("events")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let ev_type = text(ev, "type").unwrap_or_default();
            let ev_ts = number(ev, "timestamp").unwrap_or(ts);
            let ev_min = ev_ts / 60_000;
            match ev_type {
                "CHAMPION_KILL" => {
                    let killer_id = number(ev, "killerId").unwrap_or_default();
                    let team_id = if (1..=5).contains(&killer_id) {
                        blue_kills_total += 1;
                        100
                    } else if (6..=10).contains(&killer_id) {
                        red_kills_total += 1;
                        200
                    } else {
                        0
                    };
                    if !first_blood_seen && team_id != 0 {
                        first_blood_seen = true;
                        events.push(TimelineKeyEvent {
                            timestamp_ms: ev_ts,
                            minute: ev_min,
                            kind: "first-blood".to_string(),
                            team_id,
                            title: "一血爆发".to_string(),
                            detail: format!("{}拿下一血", if team_id == 100 { "蓝色方" } else { "红色方" }),
                        });
                    }
                }
                "ELITE_MONSTER_KILL" => {
                    let killer_id = number(ev, "killerId").unwrap_or_default();
                    let team_id = number(ev, "killerTeamId").unwrap_or_else(|| {
                        if (1..=5).contains(&killer_id) {
                            100
                        } else if (6..=10).contains(&killer_id) {
                            200
                        } else {
                            0
                        }
                    });
                    let monster = text(ev, "monsterType").unwrap_or_default();
                    let sub = text(ev, "monsterSubType").unwrap_or_default();
                    let label = match monster {
                        "BARON_NASHOR" => "纳什男爵",
                        "RIFTHERALD" => "峡谷先锋",
                        "HORDE" => "虚空巢虫",
                        "DRAGON" => match sub {
                            "FIRE_DRAGON" => "炼狱亚龙",
                            "WATER_DRAGON" => "海洋亚龙",
                            "EARTH_DRAGON" => "山脉亚龙",
                            "AIR_DRAGON" => "云端亚龙",
                            "HEXTECH_DRAGON" => "海克斯科技亚龙",
                            "CHEMTECH_DRAGON" => "炼金科技亚龙",
                            "ELDER_DRAGON" => "远古巨龙",
                            _ => "元素亚龙",
                        },
                        _ => "史诗野怪",
                    };
                    if team_id != 0 {
                        events.push(TimelineKeyEvent {
                            timestamp_ms: ev_ts,
                            minute: ev_min,
                            kind: "monster".to_string(),
                            team_id,
                            title: label.to_string(),
                            detail: format!("{}击杀{}", if team_id == 100 { "蓝色方" } else { "红色方" }, label),
                        });
                    }
                }
                "BUILDING_KILL" => {
                    let victim_team = number(ev, "teamId").unwrap_or_default();
                    let killer_team = if victim_team == 100 {
                        200
                    } else if victim_team == 200 {
                        100
                    } else {
                        0
                    };
                    let btype = text(ev, "buildingType").unwrap_or_default();
                    let lane = match text(ev, "laneType") {
                        Some("TOP_LANE") => "上路",
                        Some("MID_LANE") => "中路",
                        Some("BOT_LANE") => "下路",
                        _ => "",
                    };
                    let target = if btype == "INHIBITOR_BUILDING" {
                        "水晶"
                    } else {
                        "防御塔"
                    };
                    if killer_team != 0 {
                        events.push(TimelineKeyEvent {
                            timestamp_ms: ev_ts,
                            minute: ev_min,
                            kind: if btype == "INHIBITOR_BUILDING" {
                                "inhibitor"
                            } else {
                                "tower"
                            }
                            .to_string(),
                            team_id: killer_team,
                            title: format!("摧毁{lane}{target}"),
                            detail: format!(
                                "{}推掉{}{lane}{target}",
                                if killer_team == 100 { "蓝色方" } else { "红色方" },
                                if victim_team == 100 { "蓝方" } else { "红方" }
                            ),
                        });
                    }
                }
                _ => {}
            }
        }

        let mut blue_gold = 0u64;
        let mut red_gold = 0u64;
        if let Some(pframes) = frame.get("participantFrames").and_then(Value::as_object) {
            for (key, pf) in pframes {
                let pid = number(pf, "participantId")
                    .or_else(|| key.parse::<u64>().ok())
                    .unwrap_or_default();
                let gold = number(pf, "totalGold").unwrap_or_default();
                if (1..=5).contains(&pid) {
                    blue_gold += gold;
                } else if (6..=10).contains(&pid) {
                    red_gold += gold;
                }
            }
        }
        let gold_diff = blue_gold as i64 - red_gold as i64;
        if gold_diff > peak_blue_lead {
            peak_blue_lead = gold_diff;
        }
        if gold_diff < peak_red_lead {
            peak_red_lead = gold_diff;
        }
        frames.push(TimelinePoint {
            minute,
            blue_gold,
            red_gold,
            gold_diff,
            blue_kills: blue_kills_total,
            red_kills: red_kills_total,
        });
    }

    MatchTimeline {
        game_id,
        frames,
        events,
        peak_blue_lead,
        peak_red_lead,
    }
}

fn normalize_asset_path(raw: &str) -> String {
    if raw.starts_with("/lol-game-data/assets/") {
        raw.to_string()
    } else if let Some(rest) = raw.strip_prefix("/lol-game-data/assets") {
        format!("/lol-game-data/assets{rest}")
    } else if raw.starts_with('/') {
        format!("/lol-game-data/assets{}", raw.to_ascii_lowercase())
    } else {
        format!("/lol-game-data/assets/{}", raw.to_ascii_lowercase())
    }
}

fn encode_query_component(input: &str) -> String {
    let mut encoded = String::with_capacity(input.len() * 3);
    for byte in input.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(*byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

impl LcuClient {
    pub async fn get_self_puuid(&self) -> Result<String, String> {
        let current = self
            .profile_json("/lol-summoner/v1/current-summoner")
            .await
            .map_err(|_| "无法读取当前登录召唤师".to_string())?;
        text(&current, "puuid")
            .filter(|p| is_valid_puuid(p))
            .map(str::to_string)
            .ok_or_else(|| "当前召唤师信息不完整".to_string())
    }

    pub async fn search_player(&self, raw_query: &str) -> Result<SummonerOverview, String> {
        let query = raw_query.trim().replace('＃', "#");
        if query.is_empty() {
            return Err("请输入玩家名（例如 玩家名#12345）".to_string());
        }
        if let Some((name, tag)) = query.split_once('#') {
            let game_name = name.trim();
            let tag_line = tag.trim();
            if game_name.is_empty() || tag_line.is_empty() {
                return Err("请填写完整的 名字#编号".to_string());
            }
            let body = json!([{ "gameName": game_name, "tagLine": tag_line }]);
            let response = self
                .post_json_slow("/lol-summoner/v1/summoners/aliases", &body)
                .await
                .map_err(|_| "未找到该召唤师，请检查名字与编号".to_string())?;
            let first = response
                .as_array()
                .and_then(|list| list.first())
                .ok_or_else(|| "未找到该召唤师（仅支持当前大区）".to_string())?;
            return parse_summoner_overview(first)
                .ok_or_else(|| "召唤师数据格式不受支持".to_string());
        }

        if query.len() >= 32 && query.contains('-') && is_valid_puuid(&query) {
            let endpoint = format!("/lol-summoner/v2/summoners/puuid/{query}");
            let response = self
                .profile_json(&endpoint)
                .await
                .map_err(|_| "未找到该 PUUID 对应的召唤师".to_string())?;
            return parse_summoner_overview(&response)
                .ok_or_else(|| "召唤师数据格式不受支持".to_string());
        }

        let endpoint = format!(
            "/lol-summoner/v1/summoners?name={}",
            encode_query_component(&query)
        );
        let response = self
            .profile_json(&endpoint)
            .await
            .map_err(|_| "未找到该召唤师，请尝试输入完整 名字#编号".to_string())?;
        parse_summoner_overview(&response).ok_or_else(|| "召唤师数据格式不受支持".to_string())
    }

    pub async fn get_player_detail_raw(
        &self,
        puuid: &str,
        beg_index: usize,
        end_index: usize,
    ) -> Result<PlayerDetail, String> {
        if !is_valid_puuid(puuid) {
            return Err("无效的玩家标识".to_string());
        }
        let end_index = end_index.min(beg_index + 39);
        let summoner_ep = format!("/lol-summoner/v2/summoners/puuid/{puuid}");
        let ranked_ep = format!("/lol-ranked/v1/ranked-stats/{puuid}");
        let history_ep = format!(
            "/lol-match-history/v1/products/lol/{puuid}/matches?begIndex={beg_index}&endIndex={end_index}"
        );
        let mastery_ep = format!("/lol-champion-mastery/v1/{puuid}/champion-mastery");

        let (self_puuid, summoner, ranked, history, mastery, champions, queues) = tokio::join!(
            self.get_self_puuid(),
            self.profile_json(&summoner_ep),
            self.profile_json(&ranked_ep),
            self.profile_json(&history_ep),
            self.profile_json(&mastery_ep),
            self.profile_json("/lol-game-data/assets/v1/champion-summary.json"),
            self.profile_json("/lol-game-queues/v1/queues"),
        );

        let summoner_val = summoner.map_err(|_| "无法读取该玩家信息".to_string())?;
        let summoner_overview =
            parse_summoner_overview(&summoner_val).ok_or_else(|| "玩家数据异常".to_string())?;
        let champion_names = champion_name_map(champions.ok().as_ref());
        let queue_names = queue_name_map(queues.ok().as_ref());

        let mut warnings = Vec::new();
        let ranks = match ranked {
            Ok(val) => parse_ranked_entries(&val),
            Err(_) => {
                warnings.push("排位信息暂不可用".to_string());
                Vec::new()
            }
        };
        let matches = match history {
            Ok(val) => parse_player_matches(
                extract_history_games(&val),
                &summoner_overview.puuid,
                &champion_names,
                &queue_names,
            ),
            Err(_) => {
                warnings.push("近期战绩暂不可用或对方已隐藏".to_string());
                Vec::new()
            }
        };
        let mastery_list = parse_mastery(mastery.ok().as_ref(), &champion_names);
        let stats = compute_recent_stats(&matches);

        Ok(PlayerDetail {
            self_puuid: self_puuid.unwrap_or_default(),
            summoner: summoner_overview,
            ranks,
            matches,
            mastery: mastery_list,
            stats,
            saved: None,
            encountered: Vec::new(),
            warnings,
        })
    }

    pub async fn get_match_detail(&self, game_id: u64) -> Result<MatchDetail, String> {
        if game_id == 0 {
            return Err("无效的对局 ID".to_string());
        }
        let game_ep = format!("/lol-match-history/v1/games/{game_id}");
        let (self_puuid, game, champions, queues) = tokio::join!(
            self.get_self_puuid(),
            self.profile_json(&game_ep),
            self.profile_json("/lol-game-data/assets/v1/champion-summary.json"),
            self.profile_json("/lol-game-queues/v1/queues"),
        );
        let game = game.map_err(|_| "无法读取该场对局的详细战绩".to_string())?;
        let champion_names = champion_name_map(champions.ok().as_ref());
        let queue_names = queue_name_map(queues.ok().as_ref());
        parse_match_detail(
            &game,
            self_puuid.as_deref().unwrap_or_default(),
            &champion_names,
            &queue_names,
        )
    }

    pub async fn get_match_timeline(&self, game_id: u64) -> Result<MatchTimeline, String> {
        if game_id == 0 {
            return Err("无效的对局 ID".to_string());
        }
        let ep = format!("/lol-match-history/v1/game-timelines/{game_id}");
        let raw = self
            .profile_json(&ep)
            .await
            .map_err(|_| "该场对局暂无时间轴数据（部分模式或过期对局不提供）".to_string())?;
        Ok(parse_match_timeline(game_id, &raw))
    }

    pub async fn get_game_asset_maps(&self) -> Result<GameAssetMaps, String> {
        let (items_res, spells_res, perks_res, styles_res, augments_res) = tokio::join!(
            self.profile_json("/lol-game-data/assets/v1/items.json"),
            self.profile_json("/lol-game-data/assets/v1/summoner-spells.json"),
            self.profile_json("/lol-game-data/assets/v1/perks.json"),
            self.profile_json("/lol-game-data/assets/v1/perkstyles.json"),
            self.profile_json("/lol-game-data/assets/v1/cherry-augments.json"),
        );

        let mut maps = GameAssetMaps::default();

        if let Ok(items) = items_res {
            for item in items.as_array().into_iter().flatten() {
                if let (Some(id), Some(name), Some(path)) = (
                    number(item, "id"),
                    text(item, "name"),
                    text(item, "iconPath"),
                ) {
                    if id > 0 {
                        maps.items.insert(
                            id,
                            GameAssetEntry {
                                name: name.to_string(),
                                icon_path: normalize_asset_path(path),
                            },
                        );
                    }
                }
            }
        }

        if let Ok(spells) = spells_res {
            for spell in spells.as_array().into_iter().flatten() {
                if let (Some(id), Some(name), Some(path)) = (
                    number(spell, "id"),
                    text(spell, "name"),
                    text(spell, "iconPath"),
                ) {
                    if id > 0 {
                        maps.spells.insert(
                            id,
                            GameAssetEntry {
                                name: name.to_string(),
                                icon_path: normalize_asset_path(path),
                            },
                        );
                    }
                }
            }
        }

        if let Ok(perks) = perks_res {
            for perk in perks.as_array().into_iter().flatten() {
                if let (Some(id), Some(name), Some(path)) = (
                    number(perk, "id"),
                    text(perk, "name"),
                    text(perk, "iconPath"),
                ) {
                    if id > 0 {
                        maps.perks.insert(
                            id,
                            GameAssetEntry {
                                name: name.to_string(),
                                icon_path: normalize_asset_path(path),
                            },
                        );
                    }
                }
            }
        }

        if let Ok(styles) = styles_res {
            let list = styles
                .get("styles")
                .and_then(Value::as_array)
                .or_else(|| styles.as_array());
            for style in list.into_iter().flatten() {
                if let (Some(id), Some(name), Some(path)) = (
                    number(style, "id"),
                    text(style, "name"),
                    text(style, "iconPath"),
                ) {
                    if id > 0 {
                        maps.perks.insert(
                            id,
                            GameAssetEntry {
                                name: name.to_string(),
                                icon_path: normalize_asset_path(path),
                            },
                        );
                    }
                }
            }
        }

        if let Ok(augments) = augments_res {
            for aug in augments.as_array().into_iter().flatten() {
                if let (Some(id), Some(name), Some(path)) = (
                    number(aug, "id"),
                    text(aug, "nameTRA").or_else(|| text(aug, "name")),
                    text(aug, "augmentSmallIconPath").or_else(|| text(aug, "iconPath")),
                ) {
                    if id > 0 {
                        maps.augments.insert(
                            id,
                            GameAssetEntry {
                                name: name.to_string(),
                                icon_path: normalize_asset_path(path),
                            },
                        );
                    }
                }
            }
        }

        Ok(maps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_match(game_id: u64, result: &str, kills: u64, deaths: u64, assists: u64) -> PlayerMatchSummary {
        PlayerMatchSummary {
            id: format!("HN1:{game_id}"),
            game_id,
            champion_id: 67,
            champion: "薇恩".to_string(),
            result: result.to_string(),
            mode: "单双排位".to_string(),
            queue_id: 420,
            role: Some("下路".to_string()),
            champ_level: 16,
            kills,
            deaths,
            assists,
            cs: 200,
            gold: 12000,
            damage: 25000,
            duration_seconds: 1800,
            played_at_ms: game_id * 1000,
            items: vec![3153, 3124],
            trinket: 3340,
            spell1_id: 4,
            spell2_id: 7,
            largest_multi_kill: 2,
            first_blood: false,
            augments: vec![],
        }
    }

    #[test]
    fn recent_stats_ignore_remakes_and_compute_streak_and_score() {
        let stats = compute_recent_stats(&[
            sample_match(4, "remake", 0, 0, 0),
            sample_match(3, "win", 10, 2, 6),
            sample_match(2, "win", 8, 2, 4),
            sample_match(1, "loss", 2, 6, 4),
        ]);
        assert_eq!(stats.sample_size, 3);
        assert_eq!(stats.wins, 2);
        assert_eq!(stats.losses, 1);
        assert_eq!(stats.win_rate, Some(67));
        assert_eq!(stats.streak, 2);
        assert!(stats.score.unwrap_or_default() >= 60);
    }

    #[test]
    fn match_detail_splits_two_teams_objectives_and_marks_self() {
        let game: Value = serde_json::from_str(r#"{
            "gameId": 1001,
            "queueId": 420,
            "mapId": 11,
            "gameVersion": "14.23.621.1234",
            "gameDuration": 1600,
            "gameCreation": 1700000000000,
            "teams": [
                {
                    "teamId": 100, "win": "Win", "towerKills": 8, "inhibitorKills": 2,
                    "dragonKills": 3, "baronKills": 1, "riftHeraldKills": 1, "hordeKills": 4,
                    "firstBlood": true, "firstTower": true, "firstDargon": true,
                    "bans": [{ "championId": 157, "pickTurn": 1 }]
                },
                {
                    "teamId": 200, "win": "Fail", "towerKills": 2, "dragonKills": 1,
                    "bans": [{ "championId": 238, "pickTurn": 2 }]
                }
            ],
            "participantIdentities": [
                { "participantId": 1, "player": { "puuid": "p-self", "gameName": "我方ADC", "tagLine": "111" } },
                { "participantId": 2, "player": { "puuid": "p-enemy", "gameName": "敌方中单", "tagLine": "222" } }
            ],
            "participants": [
                {
                    "participantId": 1, "teamId": 100, "championId": 67, "spell1Id": 4, "spell2Id": 7,
                    "teamPosition": "BOTTOM",
                    "stats": {
                        "win": true, "champLevel": 16, "kills": 9, "deaths": 1, "assists": 5,
                        "totalMinionsKilled": 210, "neutralMinionsKilled": 10, "goldEarned": 14000, "goldSpent": 13200,
                        "totalDamageDealtToChampions": 32000, "physicalDamageDealtToChampions": 22000,
                        "magicDamageDealtToChampions": 2000, "trueDamageDealtToChampions": 8000,
                        "totalDamageTaken": 11000, "damageSelfMitigated": 9000, "totalHeal": 4500,
                        "damageDealtToTurrets": 6200, "damageDealtToObjectives": 15000,
                        "visionScore": 22, "wardsPlaced": 9, "wardsKilled": 4, "visionWardsBoughtInGame": 2,
                        "timeCCingOthers": 14, "tripleKills": 1, "largestMultiKill": 3, "firstBloodKill": true,
                        "perk0": 8008, "perkSubStyle": 8200,
                        "item0": 3153, "item1": 0, "item6": 3363
                    }
                },
                {
                    "participantId": 2, "teamId": 200, "championId": 103, "spell1Id": 4, "spell2Id": 14,
                    "teamPosition": "MIDDLE",
                    "stats": { "win": false, "champLevel": 14, "kills": 3, "deaths": 6, "assists": 2, "totalMinionsKilled": 170, "neutralMinionsKilled": 0, "goldEarned": 9800, "totalDamageDealtToChampions": 18000, "totalDamageTaken": 16000, "visionScore": 14, "item0": 3089, "item6": 3340 }
                }
            ]
        }"#).unwrap();
        let champions = HashMap::from([(67, "薇恩".to_string()), (103, "阿狸".to_string())]);
        let detail = parse_match_detail(&game, "p-self", &champions, &HashMap::new()).expect("detail");
        assert_eq!(detail.game_version, "14.23");
        assert_eq!(detail.teams.len(), 2);
        assert!(detail.teams[0].win);
        assert_eq!(detail.teams[0].dragon_kills, 3);
        assert!(detail.teams[0].first_dragon);
        assert_eq!(detail.teams[0].bans, vec![157]);
        assert!(detail.teams[0].players[0].is_self);
        assert_eq!(detail.teams[0].players[0].cs, 220);
        assert_eq!(detail.teams[0].players[0].items, vec![3153]);
        assert_eq!(detail.teams[0].players[0].trinket, 3363);
        assert_eq!(detail.teams[0].players[0].true_damage, 8000);
        assert!(!detail.teams[1].win);
        assert_eq!(detail.teams[1].players[0].champion_name, "阿狸");
    }

    #[test]
    fn match_timeline_computes_gold_diff_and_key_events() {
        let raw = json!({
            "frames": [
                {
                    "timestamp": 0,
                    "events": [],
                    "participantFrames": {
                        "1": { "participantId": 1, "totalGold": 500 },
                        "6": { "participantId": 6, "totalGold": 500 }
                    }
                },
                {
                    "timestamp": 180000,
                    "events": [
                        { "type": "CHAMPION_KILL", "timestamp": 150000, "killerId": 1 },
                        { "type": "ELITE_MONSTER_KILL", "timestamp": 175000, "killerId": 6, "monsterType": "DRAGON", "monsterSubType": "FIRE_DRAGON" }
                    ],
                    "participantFrames": {
                        "1": { "participantId": 1, "totalGold": 1600 },
                        "6": { "participantId": 6, "totalGold": 1200 }
                    }
                }
            ]
        });
        let tl = parse_match_timeline(1001, &raw);
        assert_eq!(tl.frames.len(), 2);
        assert_eq!(tl.frames[1].gold_diff, 400);
        assert_eq!(tl.peak_blue_lead, 400);
        assert_eq!(tl.events.len(), 2);
        assert_eq!(tl.events[0].kind, "first-blood");
        assert_eq!(tl.events[1].title, "炼狱亚龙");
    }
}

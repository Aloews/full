use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::json;
use slotbound_core::{FormationRow, GameCommand, GameError, GameReplay, GameState, ItemKind};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::{
    collections::HashMap,
    fs,
    net::SocketAddr,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};
use tokio::sync::RwLock;

#[derive(Clone)]
struct AppState {
    runs: Arc<RwLock<HashMap<String, GameState>>>,
    next_id: Arc<AtomicU64>,
    data_dir: Arc<PathBuf>,
    pool: Option<PgPool>,
}

#[derive(Debug)]
struct ApiError {
    status: StatusCode,
    code: &'static str,
    message: String,
}
impl ApiError {
    fn not_found() -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            code: "run_not_found",
            message: "Run not found".into(),
        }
    }
    fn storage() -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            code: "storage_failure",
            message: "The run could not be saved".into(),
        }
    }
    fn replay_unavailable() -> Self {
        Self {
            status: StatusCode::CONFLICT,
            code: "replay_unavailable",
            message: "This legacy run does not contain a complete command history".into(),
        }
    }
    fn database() -> Self {
        Self {
            status: StatusCode::SERVICE_UNAVAILABLE,
            code: "database_unavailable",
            message: "Persistent storage is temporarily unavailable".into(),
        }
    }
    fn from_game(error: GameError) -> Self {
        let status = match error {
            GameError::RunEnded
            | GameError::WrongPhase
            | GameError::NoSpins
            | GameError::NudgeSpent
            | GameError::CoreChoiceRequired
            | GameError::JourneyEventRequired
            | GameError::NoJourneyEvent
            | GameError::JourneyRouteRequired
            | GameError::NoJourneyRoute => StatusCode::CONFLICT,
            GameError::NotEnoughGold | GameError::UnitCapacityReached | GameError::InvalidNudge => {
                StatusCode::UNPROCESSABLE_ENTITY
            }
            GameError::UnitNotFound => StatusCode::NOT_FOUND,
            GameError::InvalidFormationLane => StatusCode::UNPROCESSABLE_ENTITY,
            _ => StatusCode::UNPROCESSABLE_ENTITY,
        };
        let code = match error {
            GameError::RunEnded => "run_ended",
            GameError::WrongPhase => "wrong_phase",
            GameError::NoSpins => "no_spins",
            GameError::NotEnoughGold => "not_enough_gold",
            GameError::UnitCapacityReached => "unit_capacity_reached",
            GameError::InvalidNudge => "invalid_nudge",
            GameError::NudgeSpent => "nudge_spent",
            GameError::UnitNotFound => "unit_not_found",
            GameError::SameUnit => "same_unit",
            GameError::TargetLocked => "target_locked",
            GameError::DonorLocked => "donor_locked",
            GameError::InvalidPromotion => "invalid_promotion",
            GameError::InvalidCoreChoice => "invalid_core_choice",
            GameError::CoreChoiceRequired => "core_choice_required",
            GameError::JourneyEventRequired => "journey_event_required",
            GameError::NoJourneyEvent => "no_journey_event",
            GameError::InvalidJourneyChoice => "invalid_journey_choice",
            GameError::JourneyRouteRequired => "journey_route_required",
            GameError::NoJourneyRoute => "no_journey_route",
            GameError::InvalidRouteChoice => "invalid_route_choice",
            GameError::ReplayRulesetMismatch => "replay_ruleset_mismatch",
            GameError::InvalidItem => "invalid_item",
            GameError::InvalidFormationLane => "invalid_formation_lane",
        };
        Self {
            status,
            code,
            message: error.to_string(),
        }
    }
}
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(json!({"error_code": self.code, "message": self.message})),
        )
            .into_response()
    }
}

#[derive(Deserialize)]
struct CreateRun {
    seed: Option<u64>,
}
#[derive(Deserialize)]
struct NudgeRequest {
    column: usize,
    direction: i8,
}
#[derive(Deserialize)]
struct AbsorbRequest {
    target_id: u64,
    donor_id: u64,
}
#[derive(Deserialize)]
struct PromotionRequest {
    unit_id: u64,
    choice: String,
}
#[derive(Deserialize)]
struct IndexRequest {
    index: usize,
}
#[derive(Deserialize)]
struct ItemRequest {
    item: ItemKind,
}
#[derive(Deserialize)]
struct JourneyChoiceRequest {
    index: usize,
}
#[derive(Deserialize)]
struct UnitRequest {
    unit_id: u64,
}
#[derive(Deserialize)]
struct FormationRequest {
    unit_id: u64,
    row: FormationRow,
    lane: u8,
}

fn app_state(data_dir: PathBuf, pool: Option<PgPool>) -> AppState {
    let mut runs = HashMap::new();
    if pool.is_none() {
        if let Ok(entries) = fs::read_dir(&data_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                    continue;
                }
                match fs::read(&path)
                    .ok()
                    .and_then(|bytes| serde_json::from_slice::<GameState>(&bytes).ok())
                {
                    Some(game) => {
                        runs.insert(game.run_id.clone(), game);
                    }
                    None => eprintln!("Skipping unreadable Slotbound save: {}", path.display()),
                }
            }
        }
    }

    AppState {
        runs: Arc::new(RwLock::new(runs)),
        next_id: Arc::new(AtomicU64::new(1)),
        data_dir: Arc::new(data_dir),
        pool,
    }
}

fn database_pool() -> Option<PgPool> {
    let url = std::env::var("SLOTBOUND_DATABASE_URL")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .ok()
        .filter(|value| !value.trim().is_empty());

    let Some(url) = url else {
        if std::env::var("VERCEL").is_ok() {
            panic!("SLOTBOUND_DATABASE_URL is required on Vercel; refusing ephemeral run storage");
        }
        return None;
    };

    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect_lazy(&url)
        .expect("Slotbound PostgreSQL connection URL is invalid");
    Some(pool)
}

fn default_data_dir() -> PathBuf {
    std::env::var_os("SLOTBOUND_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(".slotbound-data/runs"))
}

pub fn app() -> Router {
    app_with_storage(default_data_dir(), database_pool())
}

#[cfg(test)]
fn app_with_data_dir(data_dir: PathBuf) -> Router {
    app_with_storage(data_dir, None)
}

fn app_with_storage(data_dir: PathBuf, pool: Option<PgPool>) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/app.js", get(javascript))
        .route("/style.css", get(stylesheet))
        .route("/healthz", get(health))
        .route("/api/runs", post(create_run))
        .route("/api/runs/{run_id}", get(get_run))
        .route("/api/runs/{run_id}/replay", get(get_replay))
        .route("/api/runs/{run_id}/spin", post(spin))
        .route("/api/runs/{run_id}/nudge", post(nudge))
        .route("/api/runs/{run_id}/absorb", post(absorb))
        .route("/api/runs/{run_id}/promotion", post(promotion))
        .route("/api/runs/{run_id}/lock", post(toggle_lock))
        .route("/api/runs/{run_id}/formation", post(update_formation))
        .route("/api/runs/{run_id}/battle", post(battle))
        .route("/api/runs/{run_id}/event", post(resolve_event))
        .route("/api/runs/{run_id}/route", post(choose_route))
        .route("/api/runs/{run_id}/next-wave", post(next_wave))
        .route("/api/runs/{run_id}/core", post(choose_core))
        .route("/api/runs/{run_id}/item", post(buy_item))
        .with_state(app_state(data_dir, pool))
}
async fn save_game(data_dir: &PathBuf, game: &GameState) -> Result<(), ApiError> {
    tokio::fs::create_dir_all(data_dir)
        .await
        .map_err(|_| ApiError::storage())?;
    let filename = format!("{}.json", game.run_id);
    let final_path = data_dir.join(filename);
    let temp_path = data_dir.join(format!("{}.tmp", game.run_id));
    let bytes = serde_json::to_vec(game).map_err(|_| ApiError::storage())?;
    tokio::fs::write(&temp_path, bytes)
        .await
        .map_err(|_| ApiError::storage())?;
    tokio::fs::rename(&temp_path, &final_path)
        .await
        .map_err(|_| ApiError::storage())?;
    Ok(())
}

async fn mutate_run<F>(
    state: AppState,
    run_id: String,
    mutation: F,
) -> Result<Json<GameState>, ApiError>
where
    F: FnOnce(&mut GameState) -> Result<(), GameError>,
{
    if let Some(pool) = &state.pool {
        let mut transaction = pool.begin().await.map_err(|_| ApiError::database())?;
        let stored: Option<sqlx::types::Json<GameState>> =
            sqlx::query_scalar("SELECT state FROM slotbound_runs WHERE run_id = $1 FOR UPDATE")
                .bind(&run_id)
                .fetch_optional(&mut *transaction)
                .await
                .map_err(|_| ApiError::database())?;
        let mut game = stored.map(|row| row.0).ok_or_else(ApiError::not_found)?;
        let previous = game.clone();
        game.migrate_legacy_state();

        mutation(&mut game).map_err(ApiError::from_game)?;

        // Reads use the same path to migrate legacy saves, but avoid rewriting
        // PostgreSQL rows when neither migration nor the requested action changed state.
        if game != previous {
            sqlx::query(
                "UPDATE slotbound_runs SET state = $2, updated_at = now() WHERE run_id = $1",
            )
            .bind(&run_id)
            .bind(sqlx::types::Json(game.clone()))
            .execute(&mut *transaction)
            .await
            .map_err(|_| ApiError::database())?;
        }

        transaction
            .commit()
            .await
            .map_err(|_| ApiError::database())?;
        return Ok(Json(game));
    }

    let mut runs = state.runs.write().await;
    let game = runs.get_mut(&run_id).ok_or_else(ApiError::not_found)?;
    let previous = game.clone();
    game.migrate_legacy_state();
    if let Err(error) = mutation(game) {
        *game = previous;
        return Err(ApiError::from_game(error));
    }
    if *game != previous && save_game(&state.data_dir, game).await.is_err() {
        *game = previous;
        return Err(ApiError::storage());
    }
    Ok(Json(game.clone()))
}
async fn index() -> Html<&'static str> {
    Html(include_str!("../../../web/index.html"))
}
async fn javascript() -> Response {
    (
        [(
            axum::http::header::CONTENT_TYPE,
            "text/javascript; charset=utf-8",
        )],
        include_str!("../../../web/app.js"),
    )
        .into_response()
}
async fn stylesheet() -> Response {
    (
        [(axum::http::header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../../../web/style.css"),
    )
        .into_response()
}
async fn health(State(state): State<AppState>) -> Result<Json<serde_json::Value>, ApiError> {
    let storage = if let Some(pool) = &state.pool {
        let table: Option<String> =
            sqlx::query_scalar("SELECT to_regclass('public.slotbound_runs')::text")
                .fetch_one(pool)
                .await
                .map_err(|_| ApiError::database())?;
        if table.is_none() {
            return Err(ApiError::database());
        }
        "postgresql"
    } else {
        "local_file"
    };

    Ok(Json(json!({
        "status": "ok",
        "service": "slotbound-api",
        "storage": storage
    })))
}

async fn create_run(
    State(state): State<AppState>,
    Json(body): Json<CreateRun>,
) -> Result<Json<GameState>, ApiError> {
    let id = state.next_id.fetch_add(1, Ordering::Relaxed);
    let seed = body
        .seed
        .unwrap_or_else(|| id.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let run_id = format!("run-{seed:016x}-{nonce:x}-{id}");
    let game = GameState::new(seed, run_id.clone());

    if let Some(pool) = &state.pool {
        sqlx::query("INSERT INTO slotbound_runs (run_id, state) VALUES ($1, $2)")
            .bind(&run_id)
            .bind(sqlx::types::Json(game.clone()))
            .execute(pool)
            .await
            .map_err(|_| ApiError::database())?;
    } else {
        save_game(&state.data_dir, &game).await?;
        state.runs.write().await.insert(run_id, game.clone());
    }

    Ok(Json(game))
}
async fn get_run(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
) -> Result<Json<GameState>, ApiError> {
    // Use the same transaction/snapshot path as mutations so a legacy save is
    // migrated and durably persisted on first read rather than only in memory.
    mutate_run(state, run_id, |_| Ok(())).await
}
async fn get_replay(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
) -> Result<Json<GameReplay>, ApiError> {
    let game = mutate_run(state, run_id, |_| Ok(())).await?.0;
    game.replay_record()
        .map(Json)
        .ok_or_else(ApiError::replay_unavailable)
}
async fn spin(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
) -> Result<Json<GameState>, ApiError> {
    mutate_run(state, run_id, |game| game.apply_command(GameCommand::Spin)).await
}

async fn nudge(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
    Json(body): Json<NudgeRequest>,
) -> Result<Json<GameState>, ApiError> {
    mutate_run(state, run_id, |game| {
        game.apply_command(GameCommand::Nudge {
            column: body.column,
            direction: body.direction,
        })
    })
    .await
}

async fn absorb(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
    Json(body): Json<AbsorbRequest>,
) -> Result<Json<GameState>, ApiError> {
    mutate_run(state, run_id, |game| {
        game.apply_command(GameCommand::Absorb {
            target_id: body.target_id,
            donor_id: body.donor_id,
        })
    })
    .await
}

async fn promotion(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
    Json(body): Json<PromotionRequest>,
) -> Result<Json<GameState>, ApiError> {
    mutate_run(state, run_id, |game| {
        game.apply_command(GameCommand::ChoosePromotion {
            unit_id: body.unit_id,
            choice: body.choice,
        })
    })
    .await
}

async fn toggle_lock(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
    Json(body): Json<UnitRequest>,
) -> Result<Json<GameState>, ApiError> {
    mutate_run(state, run_id, |game| {
        game.apply_command(GameCommand::ToggleLock {
            unit_id: body.unit_id,
        })
    })
    .await
}

async fn update_formation(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
    Json(body): Json<FormationRequest>,
) -> Result<Json<GameState>, ApiError> {
    mutate_run(state, run_id, |game| {
        game.apply_command(GameCommand::SetFormation {
            unit_id: body.unit_id,
            row: body.row,
            lane: body.lane,
        })
    })
    .await
}

async fn battle(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
) -> Result<Json<GameState>, ApiError> {
    mutate_run(state, run_id, |game| {
        game.apply_command(GameCommand::Battle)
    })
    .await
}

async fn resolve_event(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
    Json(body): Json<JourneyChoiceRequest>,
) -> Result<Json<GameState>, ApiError> {
    mutate_run(state, run_id, |game| {
        game.apply_command(GameCommand::ResolveJourneyEvent {
            choice_index: body.index,
        })
    })
    .await
}

async fn choose_route(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
    Json(body): Json<JourneyChoiceRequest>,
) -> Result<Json<GameState>, ApiError> {
    mutate_run(state, run_id, |game| {
        game.apply_command(GameCommand::ChooseRoute { index: body.index })
    })
    .await
}

async fn next_wave(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
) -> Result<Json<GameState>, ApiError> {
    mutate_run(state, run_id, |game| {
        game.apply_command(GameCommand::NextWave)
    })
    .await
}

async fn choose_core(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
    Json(body): Json<IndexRequest>,
) -> Result<Json<GameState>, ApiError> {
    mutate_run(state, run_id, |game| {
        game.apply_command(GameCommand::ChooseCore { index: body.index })
    })
    .await
}

async fn buy_item(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
    Json(body): Json<ItemRequest>,
) -> Result<Json<GameState>, ApiError> {
    mutate_run(state, run_id, |game| {
        game.apply_command(GameCommand::BuyItem { item: body.item })
    })
    .await
}

#[tokio::main]
async fn main() {
    let data_dir = default_data_dir();
    let pool = database_pool();

    let port = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(3000);
    let address = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("bind API listener");
    println!("Slotbound server listening on http://{address}");
    axum::serve(listener, app_with_storage(data_dir, pool))
        .await
        .expect("serve Slotbound API");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, header},
    };
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_endpoint_is_available() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/healthz")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn create_then_read_run_round_trips() {
        let dir = std::env::temp_dir().join(format!("slotbound-api-test-{}-1", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let router = app_with_data_dir(dir.clone());
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/runs")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"seed":42}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let created: GameState = serde_json::from_slice(&bytes).unwrap();
        let spin_uri = format!("/api/runs/{}/spin", created.run_id);
        let spun = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(spin_uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(spun.status(), StatusCode::OK);
        let bytes = spun.into_body().collect().await.unwrap().to_bytes();
        let saved_after_spin: GameState = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(saved_after_spin.spins_remaining, 5);
        assert_eq!(saved_after_spin.command_history.len(), 1);
        let replay_response = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/api/runs/{}/replay", created.run_id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(replay_response.status(), StatusCode::OK);
        let replay: GameReplay = serde_json::from_slice(
            &replay_response
                .into_body()
                .collect()
                .await
                .unwrap()
                .to_bytes(),
        )
        .unwrap();
        assert_eq!(replay.seed, created.seed);
        assert_eq!(replay.commands.len(), 1);
        assert_eq!(GameState::replay(&replay).unwrap(), saved_after_spin);
        let uri = format!("/api/runs/{}", created.run_id);
        let response = router
            .clone()
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let loaded: GameState = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(loaded, saved_after_spin);
        let restored = app_with_data_dir(dir.clone());
        let response = restored
            .oneshot(
                Request::builder()
                    .uri(format!("/api/runs/{}", created.run_id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn get_run_migrates_and_persists_legacy_intermission_before_returning() {
        let dir =
            std::env::temp_dir().join(format!("slotbound-api-legacy-{}-{}", std::process::id(), 9));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let mut legacy = GameState::new(701, "legacy-api-test");
        legacy.apply_command(GameCommand::Battle).unwrap();
        assert_eq!(legacy.phase, slotbound_core::RunPhase::Intermission);

        let mut value = serde_json::to_value(&legacy).unwrap();
        let object = value.as_object_mut().unwrap();
        object.insert("ruleset_version".to_string(), serde_json::json!(1));
        for key in [
            "pending_event",
            "event_history",
            "pending_route",
            "current_route",
            "route_history",
        ] {
            object.remove(key);
        }
        let path = dir.join("legacy-api-test.json");
        fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();

        let router = app_with_data_dir(dir.clone());
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/runs/legacy-api-test")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let migrated: GameState =
            serde_json::from_slice(&response.into_body().collect().await.unwrap().to_bytes())
                .unwrap();
        assert_eq!(migrated.ruleset_version, 4);
        assert!(migrated.pending_event.is_some());
        assert!(migrated.pending_route.is_none());

        // GET must persist the migration; a fresh router must not recreate or
        // reroll the encounter on the next boot.
        let saved: GameState = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved, migrated);
        let restored = app_with_data_dir(dir.clone())
            .oneshot(
                Request::builder()
                    .uri("/api/runs/legacy-api-test")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let restored: GameState =
            serde_json::from_slice(&restored.into_body().collect().await.unwrap().to_bytes())
                .unwrap();
        assert_eq!(restored.pending_event, migrated.pending_event);
        assert_eq!(restored.event_history, migrated.event_history);

        fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn formation_endpoint_persists_player_positions_and_rejects_bad_lanes() {
        let dir =
            std::env::temp_dir().join(format!("slotbound-api-formation-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let router = app_with_data_dir(dir.clone());
        let created = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/runs")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"seed":812}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(created.status(), StatusCode::OK);
        let created: GameState =
            serde_json::from_slice(&created.into_body().collect().await.unwrap().to_bytes())
                .unwrap();
        let unit_id = created.units[0].id;
        let uri = format!("/api/runs/{}/formation", created.run_id);
        let changed = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(&uri)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(format!(
                        r#"{{"unit_id":{unit_id},"row":"back","lane":2}}"#
                    )))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(changed.status(), StatusCode::OK);
        let changed: GameState =
            serde_json::from_slice(&changed.into_body().collect().await.unwrap().to_bytes())
                .unwrap();
        assert_eq!(changed.units[0].formation_row, FormationRow::Back);
        assert_eq!(changed.units[0].formation_lane, 2);

        let invalid = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(&uri)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(format!(
                        r#"{{"unit_id":{unit_id},"row":"front","lane":3}}"#
                    )))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(invalid.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let restored = app_with_data_dir(dir.clone())
            .oneshot(
                Request::builder()
                    .uri(format!("/api/runs/{}", created.run_id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(restored.status(), StatusCode::OK);
        let restored: GameState =
            serde_json::from_slice(&restored.into_body().collect().await.unwrap().to_bytes())
                .unwrap();
        assert_eq!(restored.units[0].formation_row, FormationRow::Back);
        assert_eq!(restored.units[0].formation_lane, 2);
        fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn journey_event_choice_is_saved_and_cannot_be_replayed() {
        let dir = std::env::temp_dir().join(format!("slotbound-api-event-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let router = app_with_data_dir(dir.clone());
        let mut exercised = false;
        for seed in 1..=64u64 {
            let created = router
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/api/runs")
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(format!(r#"{{"seed":{seed}}}"#)))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(created.status(), StatusCode::OK);
            let created: GameState =
                serde_json::from_slice(&created.into_body().collect().await.unwrap().to_bytes())
                    .unwrap();
            let battled = router
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri(format!("/api/runs/{}/battle", created.run_id))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(battled.status(), StatusCode::OK);
            let battled: GameState =
                serde_json::from_slice(&battled.into_body().collect().await.unwrap().to_bytes())
                    .unwrap();
            if battled.pending_event.is_none() {
                continue;
            }

            let event_uri = format!("/api/runs/{}/event", created.run_id);
            let resolved = router
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri(&event_uri)
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(r#"{"index":1}"#))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(resolved.status(), StatusCode::OK);
            let saved: GameState =
                serde_json::from_slice(&resolved.into_body().collect().await.unwrap().to_bytes())
                    .unwrap();
            assert!(saved.pending_event.is_none());
            assert_eq!(saved.event_history.len(), 1);

            let replay = router
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri(&event_uri)
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(r#"{"index":1}"#))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(replay.status(), StatusCode::CONFLICT);
            let restored = app_with_data_dir(dir.clone())
                .oneshot(
                    Request::builder()
                        .uri(format!("/api/runs/{}", created.run_id))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(restored.status(), StatusCode::OK);
            let restored: GameState =
                serde_json::from_slice(&restored.into_body().collect().await.unwrap().to_bytes())
                    .unwrap();
            assert_eq!(restored.event_history, saved.event_history);
            assert!(restored.pending_route.is_some());
            let route_uri = format!("/api/runs/{}/route", created.run_id);
            let selected = router
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri(&route_uri)
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(r#"{"index":0}"#))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(selected.status(), StatusCode::OK);
            let selected: GameState =
                serde_json::from_slice(&selected.into_body().collect().await.unwrap().to_bytes())
                    .unwrap();
            assert!(selected.pending_route.is_none());
            assert_eq!(selected.route_history.len(), 1);
            let route_replay = router
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri(&route_uri)
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(r#"{"index":0}"#))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(route_replay.status(), StatusCode::CONFLICT);
            let restored_after_route = app_with_data_dir(dir.clone())
                .oneshot(
                    Request::builder()
                        .uri(format!("/api/runs/{}", created.run_id))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            let restored_after_route: GameState = serde_json::from_slice(
                &restored_after_route
                    .into_body()
                    .collect()
                    .await
                    .unwrap()
                    .to_bytes(),
            )
            .unwrap();
            assert_eq!(restored_after_route.route_history, selected.route_history);
            exercised = true;
            break;
        }
        assert!(
            exercised,
            "the deterministic seed sample must produce at least one survivable event"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn legacy_intermission_save_is_migrated_and_can_continue() {
        let dir = std::env::temp_dir().join(format!("slotbound-api-legacy-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let mut legacy = GameState::new(7001, "legacy-run");
        for unit in &mut legacy.units {
            unit.attack = 100;
            unit.health = 100;
            unit.current_health = None;
        }
        legacy.apply_command(GameCommand::Battle).unwrap();
        assert_eq!(legacy.phase, slotbound_core::RunPhase::Intermission);
        let mut value = serde_json::to_value(&legacy).unwrap();
        let object = value.as_object_mut().unwrap();
        object.insert("ruleset_version".to_string(), serde_json::json!(1));
        for key in [
            "pending_event",
            "pending_route",
            "current_route",
            "route_history",
        ] {
            object.remove(key);
        }
        let battle = object
            .get_mut("last_battle")
            .unwrap()
            .as_object_mut()
            .unwrap();
        for key in ["route", "allies", "enemies"] {
            battle.remove(key);
        }
        fs::write(
            dir.join("legacy-run.json"),
            serde_json::to_vec(&value).unwrap(),
        )
        .unwrap();

        let router = app_with_data_dir(dir.clone());
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/runs/legacy-run")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let migrated: GameState =
            serde_json::from_slice(&response.into_body().collect().await.unwrap().to_bytes())
                .unwrap();
        assert_eq!(migrated.ruleset_version, 4);
        assert!(migrated.pending_event.is_some());
        assert!(!migrated.command_history_complete);
        let replay = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/runs/legacy-run/replay")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(replay.status(), StatusCode::CONFLICT);

        let resolved = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/runs/legacy-run/event")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"index":1}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resolved.status(), StatusCode::OK);
        let after_event: GameState =
            serde_json::from_slice(&resolved.into_body().collect().await.unwrap().to_bytes())
                .unwrap();
        assert!(after_event.pending_event.is_none());
        assert_eq!(after_event.pending_route.as_ref().unwrap().len(), 3);

        let selected = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/runs/legacy-run/route")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"index":0}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(selected.status(), StatusCode::OK);
        let after_route: GameState =
            serde_json::from_slice(&selected.into_body().collect().await.unwrap().to_bytes())
                .unwrap();
        assert!(after_route.pending_route.is_none());
        assert_eq!(after_route.route_history.len(), 1);

        let next = router
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/runs/legacy-run/next-wave")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(next.status(), StatusCode::OK);
        let advanced: GameState =
            serde_json::from_slice(&next.into_body().collect().await.unwrap().to_bytes()).unwrap();
        assert_eq!(advanced.wave, 2);

        fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn postgres_storage_persists_run_across_router_instances() {
        let Ok(database_url) = std::env::var("TEST_DATABASE_URL") else {
            return;
        };

        let pool = PgPoolOptions::new()
            .max_connections(2)
            .connect(&database_url)
            .await
            .unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();

        let router = app_with_storage(default_data_dir(), Some(pool.clone()));
        let created = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/runs")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"seed":4242}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(created.status(), StatusCode::OK);
        let created: GameState =
            serde_json::from_slice(&created.into_body().collect().await.unwrap().to_bytes())
                .unwrap();

        let spun = router
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/runs/{}/spin", created.run_id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(spun.status(), StatusCode::OK);
        let saved: GameState =
            serde_json::from_slice(&spun.into_body().collect().await.unwrap().to_bytes()).unwrap();
        assert_eq!(saved.spins_remaining, 5);

        // A new router instance has an empty in-memory cache. The saved run must
        // still be available through PostgreSQL rather than process-local memory.
        let restarted = app_with_storage(default_data_dir(), Some(pool.clone()));
        let loaded = restarted
            .oneshot(
                Request::builder()
                    .uri(format!("/api/runs/{}", created.run_id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(loaded.status(), StatusCode::OK);
        let loaded: GameState =
            serde_json::from_slice(&loaded.into_body().collect().await.unwrap().to_bytes())
                .unwrap();
        assert_eq!(loaded, saved);

        sqlx::query("DELETE FROM slotbound_runs WHERE run_id = $1")
            .bind(&created.run_id)
            .execute(&pool)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn invalid_phase_returns_conflict_without_mutation() {
        let dir = std::env::temp_dir().join(format!("slotbound-api-test-{}-2", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let router = app_with_data_dir(dir.clone());
        let created = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/runs")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"seed":8}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        let state: GameState =
            serde_json::from_slice(&created.into_body().collect().await.unwrap().to_bytes())
                .unwrap();
        let uri = format!("/api/runs/{}/battle", state.run_id);
        let first = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(&uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(first.status(), StatusCode::OK);
        let second = router
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(&uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(second.status(), StatusCode::CONFLICT);
        fs::remove_dir_all(dir).unwrap();
    }
}

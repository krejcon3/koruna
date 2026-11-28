use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{
        SaltString,
        rand_core::{OsRng, RngCore},
    },
};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::{env, net::SocketAddr};
use tower_http::trace::TraceLayer;
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    db: PgPool,
    secure_cookie: bool,
}
#[derive(Serialize, sqlx::FromRow)]
struct User {
    id: Uuid,
    email: String,
    display_name: String,
    role: String,
}
#[derive(Deserialize)]
struct Register {
    email: String,
    password: String,
    display_name: String,
}
#[derive(Deserialize)]
struct Login {
    email: String,
    password: String,
}
#[derive(Serialize)]
struct ErrorBody {
    message: &'static str,
}
struct ApiError(StatusCode, &'static str);
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(ErrorBody { message: self.1 })).into_response()
    }
}
type ApiResult<T> = Result<T, ApiError>;
fn internal(e: impl std::fmt::Display) -> ApiError {
    tracing::error!(error = %e, "request failed");
    ApiError(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Něco se nepovedlo. Zkuste to prosím později.",
    )
}
fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}
fn valid_email(email: &str) -> bool {
    let mut p = email.split('@');
    matches!((p.next(), p.next(), p.next()), (Some(a), Some(b), None) if !a.is_empty() && b.contains('.') && !b.starts_with('.') && !b.ends_with('.') && !email.contains(char::is_whitespace))
        && email.len() <= 254
}
fn hash_password(password: String) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| e.to_string())
}
fn token_hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}
fn cookie_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .map(str::trim)
        .find_map(|s| s.strip_prefix("koruna_session="))
}
fn same_origin(headers: &HeaderMap) -> bool {
    match (
        headers.get(header::ORIGIN).and_then(|x| x.to_str().ok()),
        headers.get(header::HOST).and_then(|x| x.to_str().ok()),
    ) {
        (Some(origin), Some(host)) => origin
            .strip_prefix("https://")
            .or_else(|| origin.strip_prefix("http://"))
            .is_some_and(|v| v == host),
        (None, _) => true,
        _ => false,
    }
}
fn check_origin(headers: &HeaderMap) -> ApiResult<()> {
    if same_origin(headers) {
        Ok(())
    } else {
        Err(ApiError(
            StatusCode::FORBIDDEN,
            "Požadavek pochází z nepovolené stránky.",
        ))
    }
}
async fn session_user(state: &AppState, headers: &HeaderMap) -> ApiResult<User> {
    let token =
        cookie_token(headers).ok_or(ApiError(StatusCode::UNAUTHORIZED, "Přihlaste se prosím."))?;
    sqlx::query_as::<_, User>("SELECT u.id,u.email,u.display_name,u.role FROM sessions s JOIN users u ON u.id=s.user_id WHERE s.token_hash=$1 AND s.expires_at > now()") .bind(token_hash(token)).fetch_optional(&state.db).await.map_err(internal)?.ok_or(ApiError(StatusCode::UNAUTHORIZED,"Přihlaste se prosím."))
}
async fn new_session(state: &AppState, user: User) -> ApiResult<Response> {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    let token = URL_SAFE_NO_PAD.encode(bytes);
    sqlx::query("INSERT INTO sessions (token_hash,user_id,expires_at) VALUES ($1,$2,now() + interval '7 days')").bind(token_hash(&token)).bind(user.id).execute(&state.db).await.map_err(internal)?;
    let secure = if state.secure_cookie { "; Secure" } else { "" };
    let cookie =
        format!("koruna_session={token}; HttpOnly; SameSite=Lax; Path=/; Max-Age=604800{secure}");
    let mut response = Json(user).into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie).map_err(internal)?,
    );
    Ok(response)
}
async fn register(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<Register>,
) -> ApiResult<Response> {
    check_origin(&headers)?;
    let email = normalize_email(&input.email);
    let name = input.display_name.trim().to_owned();
    if !valid_email(&email)
        || name.is_empty()
        || name.chars().count() > 100
        || input.password.chars().count() < 12
        || input.password.len() > 1024
    {
        return Err(ApiError(
            StatusCode::BAD_REQUEST,
            "Zkontrolujte jméno a e-mail. Heslo musí mít alespoň 12 znaků.",
        ));
    }
    let hash = tokio::task::spawn_blocking(move || hash_password(input.password))
        .await
        .map_err(internal)?
        .map_err(internal)?;
    let result=sqlx::query_as::<_, User>("INSERT INTO users (id,email,password_hash,display_name) VALUES ($1,$2,$3,$4) RETURNING id,email,display_name,role").bind(Uuid::new_v4()).bind(email).bind(hash).bind(name).fetch_one(&state.db).await;
    let user = match result {
        Ok(u) => u,
        Err(sqlx::Error::Database(ref e)) if e.is_unique_violation() => {
            return Err(ApiError(
                StatusCode::CONFLICT,
                "Účet s tímto e-mailem už existuje.",
            ));
        }
        Err(e) => return Err(internal(e)),
    };
    new_session(&state, user).await
}
async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<Login>,
) -> ApiResult<Response> {
    check_origin(&headers)?;
    if input.password.len() > 1024 {
        return Err(ApiError(
            StatusCode::UNAUTHORIZED,
            "Nesprávný e-mail nebo heslo.",
        ));
    }
    let row = sqlx::query_as::<_, (Uuid, String, String, String, String)>(
        "SELECT id,email,display_name,role,password_hash FROM users WHERE email=$1",
    )
    .bind(normalize_email(&input.email))
    .fetch_optional(&state.db)
    .await
    .map_err(internal)?;
    let (id, email, display_name, role, hash) = row.ok_or(ApiError(
        StatusCode::UNAUTHORIZED,
        "Nesprávný e-mail nebo heslo.",
    ))?;
    let verified = tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash).ok().is_some_and(|h| {
            Argon2::default()
                .verify_password(input.password.as_bytes(), &h)
                .is_ok()
        })
    })
    .await
    .map_err(internal)?;
    if !verified {
        return Err(ApiError(
            StatusCode::UNAUTHORIZED,
            "Nesprávný e-mail nebo heslo.",
        ));
    }
    new_session(
        &state,
        User {
            id,
            email,
            display_name,
            role,
        },
    )
    .await
}
async fn me(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Json<User>> {
    Ok(Json(session_user(&state, &headers).await?))
}
async fn logout(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Response> {
    check_origin(&headers)?;
    if let Some(token) = cookie_token(&headers) {
        sqlx::query("DELETE FROM sessions WHERE token_hash=$1")
            .bind(token_hash(token))
            .execute(&state.db)
            .await
            .map_err(internal)?;
    }
    let secure = if state.secure_cookie { "; Secure" } else { "" };
    let mut response = StatusCode::NO_CONTENT.into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&format!(
            "koruna_session=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0{secure}"
        ))
        .map_err(internal)?,
    );
    Ok(response)
}
mod events;
mod questions;
mod quizzes;
mod results;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&env::var("DATABASE_URL")?)
        .await?;
    sqlx::migrate!().run(&db).await?;
    let args: Vec<String> = env::args().collect();
    if args.get(1).map(String::as_str) == Some("make-moderator") {
        let email = args
            .get(2)
            .ok_or("Použití: koruna-api make-moderator EMAIL")?;
        let result = sqlx::query("UPDATE users SET role='moderator' WHERE email=$1")
            .bind(normalize_email(email))
            .execute(&db)
            .await?;
        if result.rows_affected() != 1 {
            return Err("Účet neexistuje".into());
        }
        println!("Moderátorské oprávnění bylo nastaveno.");
        return Ok(());
    }
    let state = AppState {
        db,
        secure_cookie: env::var("COOKIE_SECURE").unwrap_or_else(|_| "true".into()) != "false",
    };
    let app = Router::new()
        .route("/api/health", get(|| async { StatusCode::NO_CONTENT }))
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login))
        .route("/api/auth/me", get(me))
        .route("/api/auth/logout", post(logout))
        .route("/api/me/results", get(results::my_results))
        .route(
            "/api/events",
            get(events::list_events).post(events::create_event),
        )
        .route(
            "/api/events/{id}",
            get(events::get_event).put(events::update_event),
        )
        .route(
            "/api/events/{id}/registration",
            get(events::my_registration)
                .put(events::save_registration)
                .delete(events::cancel_registration),
        )
        .route(
            "/api/events/{id}/registrations",
            get(events::list_registrations),
        )
        .route(
            "/api/events/{id}/registrations/{registration_id}",
            put(events::moderator_update_registration),
        )
        .route("/api/events/{id}/teams", get(events::list_public_teams))
        .route("/api/events/{id}/publish", post(events::publish_event))
        .route(
            "/api/events/{id}/image",
            get(events::get_image)
                .put(events::put_image)
                .delete(events::delete_image),
        )
        .route(
            "/api/questions",
            get(questions::list).post(questions::create),
        )
        .route(
            "/api/questions/{id}",
            get(questions::get).put(questions::update),
        )
        .route(
            "/api/questions/{id}/images/{slot}",
            get(questions::get_image)
                .put(questions::put_image)
                .delete(questions::delete_image),
        )
        .route("/api/quizzes", get(quizzes::list).post(quizzes::create))
        .route("/api/quizzes/{id}", get(quizzes::get).put(quizzes::update))
        .route("/api/events/{id}/quiz", put(quizzes::assign_event))
        .route("/api/events/{id}/quiz/start", post(events::start_quiz))
        .route("/api/events/{id}/quiz/finish", post(events::finish_quiz))
        .route("/api/events/{id}/results", get(results::get).put(results::save))
        .route("/api/events/{id}/results/announce", post(results::announce))
        .route("/api/events/{id}/publication", get(results::publication).post(results::publish))
        .route("/api/events/{id}/publication/images/{question_id}/{slot}", get(results::image))
        .layer(DefaultBodyLimit::max(5 * 1024 * 1024))
        .layer(TraceLayer::new_for_http())
        .with_state(state);
    let addr: SocketAddr = env::var("LISTEN_ADDR")
        .unwrap_or_else(|_| "0.0.0.0:8080".into())
        .parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr,"listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn email_is_normalized_and_validated() {
        assert_eq!(normalize_email("  TEST@Example.CZ "), "test@example.cz");
        assert!(valid_email("test@example.cz"));
        assert!(!valid_email("test@@example.cz"));
        assert!(!valid_email("test@localhost"));
    }
    #[test]
    fn origin_must_match_host() {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_static("localhost:8088"));
        headers.insert(
            header::ORIGIN,
            HeaderValue::from_static("http://localhost:8088"),
        );
        assert!(same_origin(&headers));
        headers.insert(
            header::ORIGIN,
            HeaderValue::from_static("https://evil.example"),
        );
        assert!(!same_origin(&headers));
    }
    #[test]
    fn password_hash_verifies_correct_password_only() {
        let hash = hash_password("dostatecne-dlouhe-heslo".into()).unwrap();
        let parsed = PasswordHash::new(&hash).unwrap();
        assert!(
            Argon2::default()
                .verify_password(b"dostatecne-dlouhe-heslo", &parsed)
                .is_ok()
        );
        assert!(
            Argon2::default()
                .verify_password(b"spatne-heslo", &parsed)
                .is_err()
        );
    }
}

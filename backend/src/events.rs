use super::*;
use chrono::{DateTime, Utc};
use sqlx::Postgres;

#[derive(Serialize, sqlx::FromRow)]
pub struct Event {
    id: Uuid,
    title: String,
    description: String,
    starts_at: DateTime<Utc>,
    location: String,
    address: String,
    capacity: i32,
    status: String,
    registered: i64,
    has_image: bool,
    tags: Vec<String>,
    quiz_id: Option<Uuid>,
    closed: bool,
    quiz_state: String,
}
#[derive(Deserialize)]
pub struct EventInput {
    title: String,
    description: String,
    starts_at: DateTime<Utc>,
    location: String,
    address: String,
    capacity: i32,
    status: String,
    #[serde(default)]
    tags: Vec<String>,
}
#[derive(Deserialize)]
pub struct TeamInput {
    team_name: String,
    member_count: i32,
}
#[derive(Serialize, sqlx::FromRow)]
pub struct Registration {
    id: Uuid,
    team_name: String,
    member_count: i32,
    user_id: Uuid,
}
#[derive(Serialize, sqlx::FromRow)]
pub struct TeamWithCaptain {
    id: Uuid,
    team_name: String,
    member_count: i32,
    user_id: Uuid,
    captain_name: String,
    captain_email: String,
}
const EVENT_SELECT: &str = "SELECT e.id,e.title,e.description,e.starts_at,e.location,e.address,e.capacity,e.status,e.tags,e.quiz_id,e.quiz_state,EXISTS(SELECT 1 FROM event_publications p WHERE p.event_id=e.id) AS closed,(e.image_data IS NOT NULL) AS has_image,(SELECT count(*) FROM registrations r WHERE r.event_id=e.id) AS registered FROM events e";
fn bad(msg: &'static str) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, msg)
}
fn missing() -> ApiError {
    ApiError(StatusCode::NOT_FOUND, "Akce nebyla nalezena.")
}
async fn moderator(state: &AppState, headers: &HeaderMap) -> ApiResult<User> {
    let user = session_user(state, headers).await?;
    if user.role != "moderator" {
        return Err(ApiError(
            StatusCode::FORBIDDEN,
            "Tato stránka je pouze pro moderátory.",
        ));
    }
    Ok(user)
}
fn validate_event(e: &EventInput) -> ApiResult<()> {
    if e.title.trim().is_empty()
        || e.title.len() > 200
        || e.location.trim().is_empty()
        || e.location.len() > 200
        || e.description.len() > 5000
        || e.address.len() > 500
        || !(1..=10000).contains(&e.capacity)
        || !["draft", "published"].contains(&e.status.as_str())
        || e.tags.len() > 10
        || e.tags
            .iter()
            .any(|tag| tag.trim().is_empty() || tag.chars().count() > 40)
    {
        return Err(bad("Vyplňte název, místo, datum a platnou kapacitu."));
    }
    Ok(())
}
fn normalize_tags(tags: &[String]) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();
    for tag in tags {
        let value = tag.trim();
        if !result
            .iter()
            .any(|existing| existing.to_lowercase() == value.to_lowercase())
        {
            result.push(value.to_string());
        }
    }
    result
}
fn validate_team(t: &TeamInput) -> ApiResult<()> {
    if t.team_name.trim().is_empty()
        || t.team_name.len() > 200
        || !(1..=1000).contains(&t.member_count)
    {
        return Err(bad("Vyplňte název týmu a platný počet členů."));
    }
    Ok(())
}
async fn fetch_event(db: &PgPool, id: Uuid) -> ApiResult<Event> {
    sqlx::query_as::<_, Event>(&format!("{EVENT_SELECT} WHERE e.id=$1"))
        .bind(id)
        .fetch_optional(db)
        .await
        .map_err(internal)?
        .ok_or_else(missing)
}
pub async fn list_events(
    State(s): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Vec<Event>>> {
    let is_mod = session_user(&s, &headers)
        .await
        .is_ok_and(|u| u.role == "moderator");
    let q = if is_mod {
        format!("{EVENT_SELECT} ORDER BY e.starts_at")
    } else {
        format!(
            "{EVENT_SELECT} WHERE e.status='published' AND (e.starts_at>now() OR EXISTS(SELECT 1 FROM event_publications p WHERE p.event_id=e.id)) ORDER BY e.starts_at"
        )
    };
    Ok(Json(
        sqlx::query_as::<_, Event>(&q)
            .fetch_all(&s.db)
            .await
            .map_err(internal)?,
    ))
}
pub async fn get_event(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Event>> {
    let e = fetch_event(&s.db, id).await?;
    if e.status != "published"
        && !session_user(&s, &headers)
            .await
            .is_ok_and(|u| u.role == "moderator")
    {
        return Err(missing());
    }
    Ok(Json(e))
}
pub async fn create_event(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(e): Json<EventInput>,
) -> ApiResult<Json<Event>> {
    check_origin(&headers)?;
    moderator(&s, &headers).await?;
    validate_event(&e)?;
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO events(id,title,description,starts_at,location,address,capacity,status,tags) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9)").bind(id).bind(e.title.trim()).bind(e.description.trim()).bind(e.starts_at).bind(e.location.trim()).bind(e.address.trim()).bind(e.capacity).bind(&e.status).bind(normalize_tags(&e.tags)).execute(&s.db).await.map_err(internal)?;
    Ok(Json(fetch_event(&s.db, id).await?))
}
pub async fn update_event(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(e): Json<EventInput>,
) -> ApiResult<Json<Event>> {
    check_origin(&headers)?;
    moderator(&s, &headers).await?;
    validate_event(&e)?;
    let mut tx = s.db.begin().await.map_err(internal)?;
    let current = lock_event(&mut tx, id).await?;
    if current.4 != "ready" {
        return Err(bad("Proběhlou akci nelze upravovat."));
    }
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM registrations WHERE event_id=$1")
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .map_err(internal)?;
    if i64::from(e.capacity) < count {
        return Err(bad(
            "Kapacita nemůže být nižší než počet přihlášených týmů.",
        ));
    }
    sqlx::query("UPDATE events SET title=$2,description=$3,starts_at=$4,location=$5,address=$6,capacity=$7,status=$8,tags=$9 WHERE id=$1").bind(id).bind(e.title.trim()).bind(e.description.trim()).bind(e.starts_at).bind(e.location.trim()).bind(e.address.trim()).bind(e.capacity).bind(&e.status).bind(normalize_tags(&e.tags)).execute(&mut *tx).await.map_err(internal)?;
    tx.commit().await.map_err(internal)?;
    Ok(Json(fetch_event(&s.db, id).await?))
}
async fn lock_event(
    tx: &mut sqlx::Transaction<'_, Postgres>,
    id: Uuid,
) -> ApiResult<(String, DateTime<Utc>, i32, bool, String)> {
    sqlx::query_as("SELECT status,starts_at,capacity,EXISTS(SELECT 1 FROM event_publications p WHERE p.event_id=events.id),quiz_state FROM events WHERE id=$1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(internal)?
        .ok_or_else(missing)
}
pub async fn my_registration(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Option<Registration>>> {
    let u = session_user(&s, &headers).await?;
    let e = fetch_event(&s.db, id).await?;
    if e.status != "published" && u.role != "moderator" {
        return Err(missing());
    }
    Ok(Json(sqlx::query_as::<_,Registration>("SELECT id,team_name,member_count,user_id FROM registrations WHERE event_id=$1 AND user_id=$2").bind(id).bind(u.id).fetch_optional(&s.db).await.map_err(internal)?))
}
pub async fn save_registration(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(t): Json<TeamInput>,
) -> ApiResult<Json<Registration>> {
    check_origin(&headers)?;
    let u = session_user(&s, &headers).await?;
    validate_team(&t)?;
    let mut tx = s.db.begin().await.map_err(internal)?;
    let (status, start, capacity, closed, quiz_state) = lock_event(&mut tx, id).await?;
    if status != "published" || start <= Utc::now() || closed || quiz_state != "ready" {
        return Err(bad("Registrace na tuto akci není otevřená."));
    }
    let existing=sqlx::query_as::<_,Registration>("SELECT id,team_name,member_count,user_id FROM registrations WHERE event_id=$1 AND user_id=$2").bind(id).bind(u.id).fetch_optional(&mut *tx).await.map_err(internal)?;
    let rid = if let Some(r) = existing {
        r.id
    } else {
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM registrations WHERE event_id=$1")
            .bind(id)
            .fetch_one(&mut *tx)
            .await
            .map_err(internal)?;
        if count >= i64::from(capacity) {
            return Err(ApiError(
                StatusCode::CONFLICT,
                "Kapacita akce je již naplněna.",
            ));
        }
        Uuid::new_v4()
    };
    let r=sqlx::query_as::<_,Registration>("INSERT INTO registrations(id,event_id,user_id,team_name,member_count) VALUES($1,$2,$3,$4,$5) ON CONFLICT(event_id,user_id) DO UPDATE SET team_name=excluded.team_name,member_count=excluded.member_count RETURNING id,team_name,member_count,user_id").bind(rid).bind(id).bind(u.id).bind(t.team_name.trim()).bind(t.member_count).fetch_one(&mut *tx).await.map_err(internal)?;
    tx.commit().await.map_err(internal)?;
    Ok(Json(r))
}
pub async fn cancel_registration(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    check_origin(&headers)?;
    let u = session_user(&s, &headers).await?;
    let mut tx = s.db.begin().await.map_err(internal)?;
    let (_, start, _, closed, quiz_state) = lock_event(&mut tx, id).await?;
    if start <= Utc::now() || closed || quiz_state != "ready" {
        return Err(bad("Po začátku akce už nelze registraci zrušit."));
    }
    sqlx::query("DELETE FROM registrations WHERE event_id=$1 AND user_id=$2")
        .bind(id)
        .bind(u.id)
        .execute(&mut *tx)
        .await
        .map_err(internal)?;
    tx.commit().await.map_err(internal)?;
    Ok(StatusCode::NO_CONTENT)
}
pub async fn list_registrations(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<TeamWithCaptain>>> {
    moderator(&s, &headers).await?;
    fetch_event(&s.db, id).await?;
    Ok(Json(sqlx::query_as::<_,TeamWithCaptain>("SELECT r.id,r.team_name,r.member_count,r.user_id,u.display_name AS captain_name,u.email AS captain_email FROM registrations r JOIN users u ON u.id=r.user_id WHERE r.event_id=$1 ORDER BY r.created_at").bind(id).fetch_all(&s.db).await.map_err(internal)?))
}
pub async fn moderator_update_registration(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path((id, rid)): Path<(Uuid, Uuid)>,
    Json(t): Json<TeamInput>,
) -> ApiResult<Json<Registration>> {
    check_origin(&headers)?;
    moderator(&s, &headers).await?;
    validate_team(&t)?;
    let mut tx = s.db.begin().await.map_err(internal)?;
    let (_, _, _, closed, quiz_state) = lock_event(&mut tx, id).await?;
    if closed || quiz_state != "ready" {
        return Err(bad("Po začátku akce už nelze registraci upravit."));
    }
    let r=sqlx::query_as::<_,Registration>("UPDATE registrations SET team_name=$3,member_count=$4 WHERE event_id=$1 AND id=$2 RETURNING id,team_name,member_count,user_id").bind(id).bind(rid).bind(t.team_name.trim()).bind(t.member_count).fetch_optional(&mut *tx).await.map_err(internal)?.ok_or(ApiError(StatusCode::NOT_FOUND,"Registrace nebyla nalezena."))?;
    tx.commit().await.map_err(internal)?;
    Ok(Json(r))
}

#[derive(Deserialize)]
pub struct ImageInput {
    data: String,
}

fn image_type(data: &[u8]) -> Option<&'static str> {
    if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if data.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("image/jpeg")
    } else if data.len() >= 12 && &data[..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}
pub async fn put_image(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<ImageInput>,
) -> ApiResult<StatusCode> {
    check_origin(&headers)?;
    moderator(&s, &headers).await?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(input.data)
        .map_err(|_| bad("Obrázek se nepodařilo načíst."))?;
    if bytes.len() > 3 * 1024 * 1024 {
        return Err(bad("Obrázek může mít nejvýše 3 MB."));
    }
    let mime = image_type(&bytes).ok_or(bad("Použijte obrázek JPEG, PNG nebo WebP."))?;
    let result = sqlx::query(
        "UPDATE events SET image_data=$2,image_type=$3 WHERE id=$1 AND quiz_state='ready' AND NOT EXISTS(SELECT 1 FROM event_publications p WHERE p.event_id=events.id)",
    )
    .bind(id)
    .bind(bytes)
    .bind(mime)
    .execute(&s.db)
    .await
    .map_err(internal)?;
    if result.rows_affected() == 0 {
        return Err(bad("Obrázek lze změnit jen u nadcházející akce."));
    }
    Ok(StatusCode::NO_CONTENT)
}
pub async fn delete_image(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    check_origin(&headers)?;
    moderator(&s, &headers).await?;
    let result = sqlx::query(
        "UPDATE events SET image_data=NULL,image_type=NULL WHERE id=$1 AND quiz_state='ready' AND NOT EXISTS(SELECT 1 FROM event_publications p WHERE p.event_id=events.id)",
    )
    .bind(id)
    .execute(&s.db)
    .await
    .map_err(internal)?;
    if result.rows_affected() == 0 {
        return Err(bad("Obrázek lze změnit jen u nadcházející akce."));
    }
    Ok(StatusCode::NO_CONTENT)
}
pub async fn get_image(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Response> {
    let row = sqlx::query_as::<_, (Option<Vec<u8>>, Option<String>, String)>(
        "SELECT image_data,image_type,status FROM events WHERE id=$1",
    )
    .bind(id)
    .fetch_optional(&s.db)
    .await
    .map_err(internal)?
    .ok_or_else(missing)?;
    if row.2 != "published"
        && !session_user(&s, &headers)
            .await
            .is_ok_and(|u| u.role == "moderator")
    {
        return Err(missing());
    }
    let (data, mime) = match (row.0, row.1) {
        (Some(d), Some(m)) => (d, m),
        _ => return Err(missing()),
    };
    Ok((
        [
            (header::CONTENT_TYPE, mime),
            (header::CACHE_CONTROL, "no-store".to_string()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
        ],
        data,
    )
        .into_response())
}
pub async fn publish_event(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Event>> {
    check_origin(&headers)?;
    moderator(&s, &headers).await?;
    let result = sqlx::query(
        "UPDATE events SET status='published' WHERE id=$1 AND status='draft' AND starts_at>now()",
    )
    .bind(id)
    .execute(&s.db)
    .await
    .map_err(internal)?;
    if result.rows_affected() == 0 {
        return Err(bad("Zveřejnit lze jen nadcházející koncept akce."));
    }
    Ok(Json(fetch_event(&s.db, id).await?))
}

#[derive(Serialize, sqlx::FromRow)]
pub struct PublicTeam {
    id: Uuid,
    team_name: String,
    member_count: i32,
}

pub async fn list_public_teams(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<PublicTeam>>> {
    let event = fetch_event(&s.db, id).await?;
    if event.status != "published" {
        return Err(missing());
    }
    let teams = sqlx::query_as::<_, PublicTeam>(
        "SELECT id, team_name, member_count FROM registrations WHERE event_id=$1 ORDER BY created_at",
    )
    .bind(id)
    .fetch_all(&s.db)
    .await
    .map_err(internal)?;
    Ok(Json(teams))
}

pub async fn start_quiz(State(s):State<AppState>, headers:HeaderMap, Path(id):Path<Uuid>) -> ApiResult<Json<Event>> {
    check_origin(&headers)?;
    moderator(&s,&headers).await?;
    let updated=sqlx::query("UPDATE events e SET quiz_state='running' WHERE e.id=$1 AND e.quiz_state='ready' AND e.status='published' AND EXISTS(SELECT 1 FROM quizzes q WHERE q.id=e.quiz_id AND jsonb_array_length(q.timeline)>0)").bind(id).execute(&s.db).await.map_err(internal)?;
    if updated.rows_affected()==0 { return Err(bad("Zahájit lze pouze připravený kvíz zveřejněné akce s neprázdným programem.")); }
    Ok(Json(fetch_event(&s.db,id).await?))
}
pub async fn finish_quiz(State(s):State<AppState>, headers:HeaderMap, Path(id):Path<Uuid>) -> ApiResult<Json<Event>> {
    check_origin(&headers)?;
    moderator(&s,&headers).await?;
    let updated=sqlx::query("UPDATE events SET quiz_state='finished' WHERE id=$1 AND quiz_state='running'").bind(id).execute(&s.db).await.map_err(internal)?;
    if updated.rows_affected()==0 { return Err(bad("Ukončit lze pouze spuštěný kvíz.")); }
    Ok(Json(fetch_event(&s.db,id).await?))
}

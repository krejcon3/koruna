use super::*;
use chrono::{DateTime, Utc};

#[derive(Serialize, sqlx::FromRow)]
pub struct Question {
    id: Uuid,
    kind: String,
    prompt: String,
    answers: serde_json::Value,
    correct_answer: String,
    tags: Vec<String>,
    images: Vec<String>,
    quiz_count: i64,
    last_used: Option<DateTime<Utc>>,
    use_count: i64,
}
#[derive(Deserialize)]
pub struct QuestionInput {
    kind: String,
    prompt: String,
    answers: Vec<String>,
    correct_answer: String,
    tags: Vec<String>,
}
const SELECT: &str = "SELECT q.id,q.kind,q.prompt,q.answers,q.correct_answer,q.tags, ARRAY(SELECT qi.slot FROM question_images qi WHERE qi.question_id=q.id ORDER BY qi.slot) AS images, (SELECT count(*) FROM quizzes z WHERE z.timeline::text LIKE '%' || q.id::text || '%') AS quiz_count, NULL::timestamptz AS last_used, 0::bigint AS use_count FROM questions q";
async fn moderator(s: &AppState, h: &HeaderMap) -> ApiResult<()> {
    if session_user(s, h).await?.role != "moderator" {
        return Err(ApiError(
            StatusCode::FORBIDDEN,
            "Tato stránka je pouze pro moderátory.",
        ));
    }
    Ok(())
}
fn invalid() -> ApiError {
    ApiError(
        StatusCode::BAD_REQUEST,
        "Zkontrolujte zadání, odpovědi a štítky otázky.",
    )
}
fn check(q: &QuestionInput) -> ApiResult<()> {
    if !["choice", "text"].contains(&q.kind.as_str())
        || q.prompt.len() > 5000
        || q.correct_answer.len() > 1000
        || q.tags.len() > 10
        || q.tags
            .iter()
            .any(|x| x.trim().is_empty() || x.chars().count() > 40)
        || (q.kind == "choice"
            && (q.answers.len() != 4 || !["a", "b", "c", "d"].contains(&q.correct_answer.as_str())))
        || q.answers.iter().any(|a| a.len() > 1000)
    {
        return Err(invalid());
    }
    Ok(())
}
async fn fetch(s: &AppState, id: Uuid) -> ApiResult<Question> {
    sqlx::query_as::<_, Question>(&format!("{SELECT} WHERE q.id=$1"))
        .bind(id)
        .fetch_optional(&s.db)
        .await
        .map_err(internal)?
        .ok_or(ApiError(StatusCode::NOT_FOUND, "Otázka nebyla nalezena."))
}
pub async fn list(State(s): State<AppState>, h: HeaderMap) -> ApiResult<Json<Vec<Question>>> {
    moderator(&s, &h).await?;
    Ok(Json(
        sqlx::query_as::<_, Question>(&format!("{SELECT} ORDER BY q.updated_at DESC"))
            .fetch_all(&s.db)
            .await
            .map_err(internal)?,
    ))
}
pub async fn get(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Question>> {
    moderator(&s, &h).await?;
    Ok(Json(fetch(&s, id).await?))
}
pub async fn create(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(q): Json<QuestionInput>,
) -> ApiResult<Json<Question>> {
    check_origin(&h)?;
    moderator(&s, &h).await?;
    check(&q)?;
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO questions(id,kind,prompt,answers,correct_answer,tags) VALUES($1,$2,$3,$4,$5,$6)").bind(id).bind(&q.kind).bind(q.prompt.trim()).bind(serde_json::json!(q.answers)).bind(q.correct_answer.trim()).bind(q.tags.iter().map(|x|x.trim().to_string()).collect::<Vec<_>>()).execute(&s.db).await.map_err(internal)?;
    Ok(Json(fetch(&s, id).await?))
}
pub async fn update(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
    Json(q): Json<QuestionInput>,
) -> ApiResult<Json<Question>> {
    check_origin(&h)?;
    moderator(&s, &h).await?;
    check(&q)?;
    let res=sqlx::query("UPDATE questions SET kind=$2,prompt=$3,answers=$4,correct_answer=$5,tags=$6,updated_at=now() WHERE id=$1").bind(id).bind(&q.kind).bind(q.prompt.trim()).bind(serde_json::json!(q.answers)).bind(q.correct_answer.trim()).bind(q.tags.iter().map(|x|x.trim().to_string()).collect::<Vec<_>>()).execute(&s.db).await.map_err(internal)?;
    if res.rows_affected() == 0 {
        return Err(ApiError(StatusCode::NOT_FOUND, "Otázka nebyla nalezena."));
    }
    Ok(Json(fetch(&s, id).await?))
}
#[derive(Deserialize)]
pub struct ImageInput {
    data: String,
}
fn slot_valid(s: &str) -> bool {
    ["prompt", "a", "b", "c", "d", "answer"].contains(&s)
}
fn mime(data: &[u8]) -> Option<&'static str> {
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
    h: HeaderMap,
    Path((id, slot)): Path<(Uuid, String)>,
    Json(input): Json<ImageInput>,
) -> ApiResult<StatusCode> {
    check_origin(&h)?;
    moderator(&s, &h).await?;
    if !slot_valid(&slot) {
        return Err(invalid());
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(input.data)
        .map_err(|_| invalid())?;
    if bytes.len() > 3 * 1024 * 1024 {
        return Err(ApiError(
            StatusCode::BAD_REQUEST,
            "Obrázek může mít nejvýše 3 MB.",
        ));
    }
    let kind = mime(&bytes).ok_or(invalid())?;
    fetch(&s, id).await?;
    sqlx::query("INSERT INTO question_images(question_id,slot,image_data,image_type) VALUES($1,$2,$3,$4) ON CONFLICT(question_id,slot) DO UPDATE SET image_data=excluded.image_data,image_type=excluded.image_type").bind(id).bind(slot).bind(bytes).bind(kind).execute(&s.db).await.map_err(internal)?;
    Ok(StatusCode::NO_CONTENT)
}
pub async fn get_image(
    State(s): State<AppState>,
    h: HeaderMap,
    Path((id, slot)): Path<(Uuid, String)>,
) -> ApiResult<Response> {
    moderator(&s, &h).await?;
    let (data, kind): (Vec<u8>, String) = sqlx::query_as(
        "SELECT image_data,image_type FROM question_images WHERE question_id=$1 AND slot=$2",
    )
    .bind(id)
    .bind(slot)
    .fetch_optional(&s.db)
    .await
    .map_err(internal)?
    .ok_or(ApiError(StatusCode::NOT_FOUND, "Obrázek nebyl nalezen."))?;
    Ok((
        [
            (header::CONTENT_TYPE, kind),
            (header::CACHE_CONTROL, "no-store".into()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".into()),
        ],
        data,
    )
        .into_response())
}
pub async fn delete_image(
    State(s): State<AppState>,
    h: HeaderMap,
    Path((id, slot)): Path<(Uuid, String)>,
) -> ApiResult<StatusCode> {
    check_origin(&h)?;
    moderator(&s, &h).await?;
    if !slot_valid(&slot) {
        return Err(invalid());
    }
    sqlx::query("DELETE FROM question_images WHERE question_id=$1 AND slot=$2")
        .bind(id)
        .bind(slot)
        .execute(&s.db)
        .await
        .map_err(internal)?;
    Ok(StatusCode::NO_CONTENT)
}

use super::*;
use chrono::{DateTime, Utc};
use std::collections::HashSet;
#[derive(Serialize, sqlx::FromRow)]
pub struct Quiz {
    id: Uuid,
    title: String,
    description: String,
    timeline: serde_json::Value,
    tags: Vec<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}
#[derive(Deserialize)]
pub struct QuizInput {
    title: String,
    description: String,
    timeline: Vec<Item>,
    #[serde(default)]
    tags: Vec<String>,
}
#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Item {
    Question {
        question_id: Uuid,
    },
    Pause {
        minutes: u16,
    },
    Group {
        title: String,
        question_ids: Vec<Uuid>,
    },
}
#[derive(Deserialize)]
pub struct Assign {
    quiz_id: Option<Uuid>,
}
fn bad(message: &'static str) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, message)
}
async fn moderator(s: &AppState, h: &HeaderMap) -> ApiResult<()> {
    if session_user(s, h).await?.role != "moderator" {
        return Err(ApiError(
            StatusCode::FORBIDDEN,
            "Tato stránka je pouze pro moderátory.",
        ));
    }
    Ok(())
}
fn normalize_tags(tags: &[String]) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();
    for tag in tags {
        let trimmed = tag.trim();
        if !result
            .iter()
            .any(|existing| existing.to_lowercase() == trimmed.to_lowercase())
        {
            result.push(trimmed.to_string());
        }
    }
    result
}
async fn validate(s: &AppState, q: &QuizInput) -> ApiResult<()> {
    if q.title.trim().is_empty()
        || q.title.chars().count() > 200
        || q.description.len() > 5000
        || q.timeline.len() > 500
        || q.tags.len() > 10
        || q.tags
            .iter()
            .any(|tag| tag.trim().is_empty() || tag.chars().count() > 40)
    {
        return Err(bad("Vyplňte název a zkontrolujte obsah kvízu."));
    }
    let mut ids = HashSet::new();
    for item in &q.timeline {
        match item {
            Item::Question { question_id } => {
                ids.insert(*question_id);
            }
            Item::Pause { minutes } if *minutes > 0 && *minutes <= 240 => {}
            Item::Group {
                title,
                question_ids,
            } if !title.trim().is_empty()
                && title.chars().count() <= 100
                && question_ids.len() <= 500 =>
            {
                ids.extend(question_ids.iter().copied());
            }
            _ => return Err(bad("Zkontrolujte skupinu nebo délku pauzy.")),
        }
    }
    if !ids.is_empty() {
        let ids: Vec<_> = ids.into_iter().collect();
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM questions WHERE id=ANY($1)")
            .bind(&ids)
            .fetch_one(&s.db)
            .await
            .map_err(internal)?;
        if n as usize != ids.len() {
            return Err(bad("Některá otázka již neexistuje."));
        }
    }
    Ok(())
}
async fn fetch(s: &AppState, id: Uuid) -> ApiResult<Quiz> {
    sqlx::query_as::<_, Quiz>(
        "SELECT id,title,description,timeline,tags,created_at,updated_at FROM quizzes WHERE id=$1",
    )
    .bind(id)
    .fetch_optional(&s.db)
    .await
    .map_err(internal)?
    .ok_or(ApiError(StatusCode::NOT_FOUND, "Kvíz nebyl nalezen."))
}
pub async fn list(State(s): State<AppState>, h: HeaderMap) -> ApiResult<Json<Vec<Quiz>>> {
    moderator(&s, &h).await?;
    Ok(Json(sqlx::query_as::<_,Quiz>("SELECT id,title,description,timeline,tags,created_at,updated_at FROM quizzes ORDER BY updated_at DESC").fetch_all(&s.db).await.map_err(internal)?))
}
pub async fn get(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Quiz>> {
    moderator(&s, &h).await?;
    Ok(Json(fetch(&s, id).await?))
}
pub async fn create(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(q): Json<QuizInput>,
) -> ApiResult<Json<Quiz>> {
    check_origin(&h)?;
    moderator(&s, &h).await?;
    validate(&s, &q).await?;
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO quizzes(id,title,description,timeline,tags) VALUES($1,$2,$3,$4,$5)")
        .bind(id)
        .bind(q.title.trim())
        .bind(q.description.trim())
        .bind(serde_json::json!(q.timeline))
        .bind(normalize_tags(&q.tags))
        .execute(&s.db)
        .await
        .map_err(internal)?;
    Ok(Json(fetch(&s, id).await?))
}
pub async fn update(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
    Json(q): Json<QuizInput>,
) -> ApiResult<Json<Quiz>> {
    check_origin(&h)?;
    moderator(&s, &h).await?;
    validate(&s, &q).await?;
    let n = sqlx::query(
        "UPDATE quizzes SET title=$2,description=$3,timeline=$4,tags=$5,updated_at=now() WHERE id=$1",
    )
    .bind(id)
    .bind(q.title.trim())
    .bind(q.description.trim())
    .bind(serde_json::json!(q.timeline))
        .bind(normalize_tags(&q.tags))
    .execute(&s.db)
    .await
    .map_err(internal)?;
    if n.rows_affected() == 0 {
        return Err(ApiError(StatusCode::NOT_FOUND, "Kvíz nebyl nalezen."));
    }
    Ok(Json(fetch(&s, id).await?))
}
pub async fn assign_event(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<Assign>,
) -> ApiResult<StatusCode> {
    check_origin(&h)?;
    moderator(&s, &h).await?;
    if let Some(q) = input.quiz_id {
        fetch(&s, q).await?;
    }
    let r = sqlx::query("UPDATE events SET quiz_id=$2 WHERE id=$1 AND quiz_state='ready' AND NOT EXISTS(SELECT 1 FROM event_publications p WHERE p.event_id=events.id)")
        .bind(id)
        .bind(input.quiz_id)
        .execute(&s.db)
        .await
        .map_err(internal)?;
    if r.rows_affected() == 0 {
        return Err(bad("Kvíz lze přiřadit pouze před jeho zahájením."));
    }
    Ok(StatusCode::NO_CONTENT)
}

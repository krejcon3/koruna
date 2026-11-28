use super::*;
use chrono::{DateTime, Utc};
use std::collections::HashSet;
#[derive(Serialize, sqlx::FromRow)]
pub struct Quiz {
    id: Uuid,
    title: String,
    description: String,
    timeline: serde_json::Value,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}
#[derive(Deserialize)]
pub struct QuizInput {
    title: String,
    description: String,
    timeline: Vec<Item>,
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
async fn validate(s: &AppState, q: &QuizInput) -> ApiResult<()> {
    if q.title.trim().is_empty()
        || q.title.chars().count() > 200
        || q.description.len() > 5000
        || q.timeline.len() > 500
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
        "SELECT id,title,description,timeline,created_at,updated_at FROM quizzes WHERE id=$1",
    )
    .bind(id)
    .fetch_optional(&s.db)
    .await
    .map_err(internal)?
    .ok_or(ApiError(StatusCode::NOT_FOUND, "Kvíz nebyl nalezen."))
}
pub async fn list(State(s): State<AppState>, h: HeaderMap) -> ApiResult<Json<Vec<Quiz>>> {
    moderator(&s, &h).await?;
    Ok(Json(sqlx::query_as::<_,Quiz>("SELECT id,title,description,timeline,created_at,updated_at FROM quizzes ORDER BY updated_at DESC").fetch_all(&s.db).await.map_err(internal)?))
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
    sqlx::query("INSERT INTO quizzes(id,title,description,timeline) VALUES($1,$2,$3,$4)")
        .bind(id)
        .bind(q.title.trim())
        .bind(q.description.trim())
        .bind(serde_json::json!(q.timeline))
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
        "UPDATE quizzes SET title=$2,description=$3,timeline=$4,updated_at=now() WHERE id=$1",
    )
    .bind(id)
    .bind(q.title.trim())
    .bind(q.description.trim())
    .bind(serde_json::json!(q.timeline))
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
    let r = sqlx::query("UPDATE events SET quiz_id=$2 WHERE id=$1 AND starts_at>now()")
        .bind(id)
        .bind(input.quiz_id)
        .execute(&s.db)
        .await
        .map_err(internal)?;
    if r.rows_affected() == 0 {
        return Err(bad("Kvíz lze přiřadit pouze k nadcházející akci."));
    }
    Ok(StatusCode::NO_CONTENT)
}

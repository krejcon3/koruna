use super::*;
use std::collections::HashSet;

#[derive(Serialize, sqlx::FromRow)]
pub struct ResultRow { registration_id: Uuid, team_name: String, score_half: Option<i32> }
#[derive(Serialize)]
pub struct Results { teams: Vec<ResultRow>, announced: bool, published: bool }
#[derive(Deserialize)]
pub struct Score { registration_id: Uuid, score_half: Option<i32> }
#[derive(Deserialize)]
pub struct Scores { scores: Vec<Score> }
#[derive(Serialize, sqlx::FromRow)]
pub struct Publication { quiz: serde_json::Value, questions: serde_json::Value }
fn bad(s: &'static str) -> ApiError { ApiError(StatusCode::BAD_REQUEST, s) }
async fn moderator(s: &AppState, h: &HeaderMap) -> ApiResult<()> {
    if session_user(s,h).await?.role != "moderator" { return Err(ApiError(StatusCode::FORBIDDEN,"Tato stránka je pouze pro moderátory.")); }
    Ok(())
}
async fn results(s: &AppState,id: Uuid) -> ApiResult<Results> {
    let (announced,published): (bool,bool) = sqlx::query_as("SELECT results_announced_at IS NOT NULL, EXISTS(SELECT 1 FROM event_publications p WHERE p.event_id=e.id) FROM events e WHERE e.id=$1").bind(id).fetch_optional(&s.db).await.map_err(internal)?.ok_or(ApiError(StatusCode::NOT_FOUND,"Akce nebyla nalezena."))?;
    let teams=sqlx::query_as::<_,ResultRow>("SELECT id AS registration_id,team_name,score_half FROM registrations WHERE event_id=$1 ORDER BY score_half DESC NULLS LAST,team_name,id").bind(id).fetch_all(&s.db).await.map_err(internal)?;
    Ok(Results {teams,announced,published})
}
pub async fn get(State(s):State<AppState>,h:HeaderMap,Path(id):Path<Uuid>) -> ApiResult<Json<Results>> {
    let value=results(&s,id).await?;
    if !value.published { moderator(&s,&h).await?; }
    Ok(Json(value))
}
pub async fn save(State(s):State<AppState>,h:HeaderMap,Path(id):Path<Uuid>,Json(input):Json<Scores>) -> ApiResult<Json<Results>> {
    check_origin(&h)?;moderator(&s,&h).await?;
    let mut ids=HashSet::new();
    if input.scores.len()>10000 || input.scores.iter().any(|r| !ids.insert(r.registration_id) || r.score_half.is_some_and(|v| !(0..=200000).contains(&v))) {return Err(bad("Zkontrolujte zadané body."));}
    let mut tx=s.db.begin().await.map_err(internal)?;
    let state:String=sqlx::query_scalar("SELECT quiz_state FROM events WHERE id=$1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await.map_err(internal)?.ok_or(ApiError(StatusCode::NOT_FOUND,"Akce nebyla nalezena."))?;
    if state != "finished" {return Err(bad("Body lze zadávat pouze po ukončení kvízu a před uzavřením akce."));}
    let actual:Vec<Uuid>=sqlx::query_scalar("SELECT id FROM registrations WHERE event_id=$1").bind(id).fetch_all(&mut *tx).await.map_err(internal)?;
    if actual.len()!=ids.len() || actual.iter().any(|i| !ids.contains(i)) {return Err(bad("Seznam týmů se změnil. Obnovte stránku."));}
    for score in input.scores {sqlx::query("UPDATE registrations SET score_half=$3 WHERE event_id=$1 AND id=$2").bind(id).bind(score.registration_id).bind(score.score_half).execute(&mut *tx).await.map_err(internal)?;}
    sqlx::query("UPDATE events SET results_announced_at=NULL WHERE id=$1").bind(id).execute(&mut *tx).await.map_err(internal)?;
    tx.commit().await.map_err(internal)?;Ok(Json(results(&s,id).await?))
}
pub async fn announce(State(s):State<AppState>,h:HeaderMap,Path(id):Path<Uuid>) -> ApiResult<StatusCode> {
    check_origin(&h)?;moderator(&s,&h).await?;
    let updated=sqlx::query("UPDATE events e SET results_announced_at=now() WHERE e.id=$1 AND e.quiz_state='finished' AND NOT EXISTS(SELECT 1 FROM event_publications p WHERE p.event_id=e.id) AND EXISTS(SELECT 1 FROM registrations r WHERE r.event_id=e.id) AND NOT EXISTS(SELECT 1 FROM registrations r WHERE r.event_id=e.id AND r.score_half IS NULL)").bind(id).execute(&s.db).await.map_err(internal)?;
    if updated.rows_affected()==0 {return Err(bad("Nejprve uložte body všech týmů."));}Ok(StatusCode::NO_CONTENT)
}
pub async fn publish(State(s):State<AppState>,h:HeaderMap,Path(id):Path<Uuid>) -> ApiResult<StatusCode> {
    check_origin(&h)?;moderator(&s,&h).await?;
    let mut tx=s.db.begin().await.map_err(internal)?;
    let q:Option<Uuid>=sqlx::query_scalar("SELECT quiz_id FROM events WHERE id=$1 AND status='published' AND quiz_state='finished' AND EXISTS(SELECT 1 FROM registrations r WHERE r.event_id=events.id) AND NOT EXISTS(SELECT 1 FROM registrations r WHERE r.event_id=events.id AND r.score_half IS NULL) FOR UPDATE").bind(id).fetch_optional(&mut *tx).await.map_err(internal)?.flatten();
    let q=q.ok_or(bad("Akci lze uzavřít po ukončení kvízu a vyplnění bodů všech týmů."))?;
    let quiz:serde_json::Value=sqlx::query_scalar("SELECT jsonb_build_object('title',title,'description',description,'timeline',timeline,'tags',tags) FROM quizzes WHERE id=$1").bind(q).fetch_one(&mut *tx).await.map_err(internal)?;
    let questions:serde_json::Value=sqlx::query_scalar("SELECT COALESCE(jsonb_agg(jsonb_build_object('id',id,'kind',kind,'prompt',prompt,'answers',answers,'correct_answer',correct_answer,'images',ARRAY(SELECT slot FROM question_images WHERE question_id=questions.id))), '[]'::jsonb) FROM questions WHERE id::text IN (SELECT item->>'question_id' FROM jsonb_array_elements($1::jsonb->'timeline') item WHERE item->>'type'='question' UNION SELECT jsonb_array_elements_text(item->'question_ids') FROM jsonb_array_elements($1::jsonb->'timeline') item WHERE item->>'type'='group')").bind(&quiz).fetch_one(&mut *tx).await.map_err(internal)?;
    let inserted=sqlx::query("INSERT INTO event_publications(event_id,quiz,questions) VALUES($1,$2,$3) ON CONFLICT DO NOTHING").bind(id).bind(&quiz).bind(&questions).execute(&mut *tx).await.map_err(internal)?;
    if inserted.rows_affected()==0{return Err(bad("Kvíz už byl zveřejněn."));}
    sqlx::query("INSERT INTO event_publication_images(event_id,question_id,slot,image_data,image_type) SELECT $1,qi.question_id,qi.slot,qi.image_data,qi.image_type FROM question_images qi WHERE qi.question_id::text IN (SELECT item->>'id' FROM jsonb_array_elements($2::jsonb) item)").bind(id).bind(&questions).execute(&mut *tx).await.map_err(internal)?;
    sqlx::query("UPDATE events SET quiz_state='closed' WHERE id=$1").bind(id).execute(&mut *tx).await.map_err(internal)?;
    tx.commit().await.map_err(internal)?;Ok(StatusCode::NO_CONTENT)
}
pub async fn publication(State(s):State<AppState>,Path(id):Path<Uuid>) -> ApiResult<Json<Publication>> {
    Ok(Json(sqlx::query_as::<_,Publication>("SELECT quiz,questions FROM event_publications WHERE event_id=$1").bind(id).fetch_optional(&s.db).await.map_err(internal)?.ok_or(ApiError(StatusCode::NOT_FOUND,"Zveřejněný kvíz nebyl nalezen."))?))
}
pub async fn image(State(s):State<AppState>,Path((id,qid,slot)):Path<(Uuid,Uuid,String)>) -> ApiResult<Response> {
    let (data,mime):(Vec<u8>,String)=sqlx::query_as("SELECT image_data,image_type FROM event_publication_images WHERE event_id=$1 AND question_id=$2 AND slot=$3").bind(id).bind(qid).bind(slot).fetch_optional(&s.db).await.map_err(internal)?.ok_or(ApiError(StatusCode::NOT_FOUND,"Obrázek nebyl nalezen."))?;
    Ok(([(header::CONTENT_TYPE,mime),(header::X_CONTENT_TYPE_OPTIONS,"nosniff".into())],data).into_response())
}
#[derive(Serialize,sqlx::FromRow)]
pub struct MyResult { event_id:Uuid, event_title:String, starts_at:chrono::DateTime<chrono::Utc>, team_name:String, score_half:i32 }
pub async fn my_results(State(s):State<AppState>,h:HeaderMap) -> ApiResult<Json<Vec<MyResult>>> {
    let user=session_user(&s,&h).await?;
    Ok(Json(sqlx::query_as::<_,MyResult>("SELECT e.id AS event_id,e.title AS event_title,e.starts_at,r.team_name,r.score_half FROM registrations r JOIN events e ON e.id=r.event_id JOIN event_publications p ON p.event_id=e.id WHERE r.user_id=$1 AND r.score_half IS NOT NULL ORDER BY e.starts_at DESC").bind(user.id).fetch_all(&s.db).await.map_err(internal)?))
}

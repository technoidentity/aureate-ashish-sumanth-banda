
use academy_api::{ApiResult,task};
use axum::{Router,Json,extract::{State,Path,Request},http::{StatusCode,HeaderValue},middleware::{self,Next},response::{IntoResponse,Response},routing::get};
use serde::Deserialize;use serde_json::{json,Value};use sqlx::PgPool;use utoipa::{OpenApi,ToSchema};
#[derive(Deserialize,ToSchema)]
struct NewTask{project_id:i64,title:String}
#[utoipa::path(post,path="/tasks",request_body=NewTask,responses((status=201,description="Created")))]
async fn create(State(db):State<PgPool>,Json(t):Json<NewTask>)->ApiResult<Response>{
    let id:i64=sqlx::query_scalar("INSERT INTO tasks(project_id,title) VALUES($1,$2) RETURNING id").bind(t.project_id).bind(t.title).fetch_one(&db).await?;
    let mut response=(StatusCode::OK,Json(task(&db,id).await?)).into_response();
    response.headers_mut().insert("location",HeaderValue::from_str(&format!("/tasks/{id}")).unwrap());Ok(response)
}
async fn read(State(db):State<PgPool>,Path(id):Path<i64>)->ApiResult<Json<Value>>{Ok(Json(task(&db,id).await?))}
async fn delete(State(db):State<PgPool>,Path(id):Path<i64>)->ApiResult<StatusCode>{
    task(&db,id).await?;sqlx::query("DELETE FROM tasks WHERE id=$1").bind(id).execute(&db).await?;Ok(StatusCode::NO_CONTENT)
}
async fn representation(req:Request,next:Next)->Response{
    let _accept=req.headers().get("accept");next.run(req).await
}
#[derive(OpenApi)]#[openapi(paths(create),components(schemas(NewTask)))]struct ApiDoc;
#[tokio::main(flavor="current_thread")]
async fn main(){let db=academy_api::database().await;
    let app=Router::new().route("/tasks",axum::routing::post(create)).route("/tasks/{id}",get(read).delete(delete))
        .route("/openapi.json",get(||async{Json(json!(ApiDoc::openapi()))})).with_state(db).layer(middleware::from_fn(representation));academy_api::serve(app).>
}
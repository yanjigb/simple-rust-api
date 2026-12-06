use crate::state::AppState;

mod models;
mod state;
mod routes;
mod handlers;

#[tokio::main]
async fn main() {
    let state = AppState::new();
    let app = routes::app(state);
    let listener = tokio::net::TcpListener::bind
    ("0.0.0.0:3000").await.unwrap();

    println!("Task r running on http://localhost:3000");

    axum::serve(listener, app).await.unwrap();
}

// async fn root() -> &'static str {
//     "task is alive"
// }

// async fn health() -> &'static str {
//     "Ok"
// }


// // ----------
// // async fn list_tasks(Query(params): Query<HashMap<String, String>>) -> String {
// //     let filter = params.get("done")
// //     .map_or("everything".to_string(), |v| format!("done={}", v));

// //     format!("listing tasks, filter: {}", filter)
    
// // }

// async fn list_tasks() -> Json<Vec<Task>> {
//     Json(seed_tasks())    
// }

// async fn create_tasks(Json(payload): Json<CreateTask>) -> (StatusCode, Json<Task>) {
    
//     let task = Task {
//         id: 99,
//         title: payload.title,
//         done: false
//     };

//     (StatusCode::CREATED, Json(task))
// }


// // -------
// // async fn get_task(Path(id): Path<u32>) -> String {
// //     format!("good {}", id)
// // }

// async fn get_task(Path(id): Path<u32>) -> Result<Json<Task>, StatusCode> {
//     let task_list = seed_tasks();

//     task_list
//         .into_iter()
//         .find(|t| t.id ==id)
//         .map(Json)
//         .ok_or(StatusCode::NOT_FOUND)

// }
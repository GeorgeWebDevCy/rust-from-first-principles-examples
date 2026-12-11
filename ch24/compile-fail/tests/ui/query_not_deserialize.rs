// `Query` fills in a struct from the query string, so the struct must be `Deserialize`.
use axum::extract::Query;
use axum::routing::get;
use axum::Router;

struct Filter {
    title: String,
}

#[axum::debug_handler]
async fn list(Query(filter): Query<Filter>) -> String {
    filter.title
}

fn main() {
    let _app: Router = Router::new().route("/", get(list));
}

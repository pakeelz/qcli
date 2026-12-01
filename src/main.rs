use crate::api::process;

mod api;
mod app;
mod tui;

#[tokio::main]
async fn main() {
    let res = api::get_all_surah().await.data;
    process(&res).await
}

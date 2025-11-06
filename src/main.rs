use lumi::get_text;
use lumi::send_text::send_text;

#[tokio::main]
async fn main() {
    send_text().await.unwrap();
}

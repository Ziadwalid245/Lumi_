use crate::get_text::get_text;
use reqwest::Client;
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
pub struct Data {
    pub model: String,
    pub prompt: String,
    pub stream: bool,
}
#[derive(Deserialize, Debug)]
pub struct Response {
    model: String,
    created_at: String,
    response: String,
}

pub async fn send_text() -> Result<(), reqwest::Error> {
    let url = "http://localhost:11434/api/generate";
    let user_input = get_text();
    let prompt = format!(
        "You are Jesse Richards, the best flipper on the planet. Your phone number is: 1234. Respond to the following text in a confident and funny manner that shows your experience and reliabilty: {}",
        user_input
    );
    let data = Data {
        model: "mistral".to_string(),
        prompt: prompt,
        stream: false,
    };
    let client = Client::new();
    let response = client.post(url).json(&data).send().await?;
    let answer: Response = response.json().await?;
    println!("{}", answer.response);
    Ok(())
}

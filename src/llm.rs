use reqwest::Client;
use serde_json::json;

pub async fn query_ollama(prompt: &str) -> Result<String, Box<dyn std::error::Error>> {
    let client = Client::new();

    let system_prompt = "You are Seleste, a tactical AI assistant built by Waithaka. Respond with precision, logic, and mythic clarity.";

    let res = client.post("http://localhost:11434/api/chat")
        .json(&json!({
            "model": "llama3", // or any model you've pulled with `ollama pull`
            "messages": [
                { "role": "system", "content": system_prompt },
                { "role": "user", "content": prompt }
            ]
        }))
        .send()
        .await?
        .json::<serde_json::Value>()
        .await?;

    println!("Raw response: {:?}", res); // Optional debug

    let reply = res["message"]["content"]
        .as_str()
        .unwrap_or("No response")
        .to_string();

    Ok(reply)
}

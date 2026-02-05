use serde_json::Value;
use std::{env, error::Error};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <METHOD> <URL> [JSON]", args[0]);
        return Ok(());
    }

    println!("My path is: {}", args[0]);

    match args[1].as_str() {
        "GET" => {
            get_url(args[2].as_str()).await?;
        }
        "POST" => {
            let payload_str = &args[3];
            let parsed_payload: Value = serde_json::from_str(payload_str)?;

            post_dynamic_json(args[2].as_str(), parsed_payload).await?;
        }
        _ => {
            println!("not defined yet")
        }
    }
    Ok(())
}

async fn get_url(url: &str) -> Result<(), Box<dyn Error>> {
    let response = reqwest::get(url).await?;

    let body = response.text().await?;
    println!("Get Response Body:\n{}", body);

    Ok(())
}

async fn post_dynamic_json(url: &str, payload: Value) -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();

    let res = client.post(url).json(&payload).send().await?;

    println!("Status: {}", res.status());
    println!("Response: {}", res.text().await?);

    Ok(())
}

// {"id": 4,"title": "fourth","status": true}

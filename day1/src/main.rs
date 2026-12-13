use reqwest::header::COOKIE;
use std::{collections::HashMap, env};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let request_url = "https://adventofcode.com/2026/day/1/input";
    // println!("{}", request_url);

    let token = env::var("COOKIE")?;

    let client = reqwest::blocking::Client::new();
    let response = client
        .get(request_url)
        .header(COOKIE, format!("session={}", token))
        .send()?;

    println!("Status: {}", response.status());
    if !response.status().is_success() {
        let reason = response
            .status()
            .canonical_reason()
            .unwrap_or("Unknown error");

        eprintln!("Request failed: {}", reason);
        std::process::exit(1);
    }
    let body = match response.text() {
        Ok(val) => val,
        Err(err) => {
            println!("Error: {}", err);
            return Err(Box::new(err));
        }
    };
    // println!("Body: {:?}", body);
    let numbers: Vec<u32> = body
        .split('\n')
        .filter_map(|x| x.parse::<u32>().ok())
        .collect();

    let mut counts: HashMap<u32, u32> = HashMap::new();
    for n in numbers {
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut count_vec: Vec<(u32, u32)> = counts.into_iter().collect();
    count_vec.sort_by_key(|b| std::cmp::Reverse(b.1));

    let ans_first = count_vec[0].0 * count_vec[1].0 * count_vec[2].0;
    println!("{}", ans_first);

    let last_three_product = count_vec[count_vec.len() - 1].0
        * count_vec[count_vec.len() - 2].0
        * count_vec[count_vec.len() - 3].0;
    println!("{}", last_three_product);
    Ok(())
}

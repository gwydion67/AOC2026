use reqwest::header::COOKIE;
use std::{collections::HashMap, env};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    /*
        r -> 0
        o -> 1
        y -> 2
        g -> 3
        b -> 4
        v -> 5
    */
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(usize)]
    enum Moves {
        Red = 0,
        Orange = 1,
        Yellow = 2,
        Green = 3,
        Blue = 4,
        Violet = 5,
    }

    impl Moves {
        fn from_char(c: char) -> Result<Self, String> {
            match c {
                'r' => Ok(Self::Red),
                'o' => Ok(Self::Orange),
                'y' => Ok(Self::Yellow),
                'g' => Ok(Self::Green),
                'b' => Ok(Self::Blue),
                'v' => Ok(Self::Violet),
                _ => Err(format!("Invalid Character: '{}'", c)),
            }
        }
    }

    let request_url = "https://adventofcode.com/2026/day/2/input";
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

        return Err(format!("Request failed ({}): {}", response.status(), reason).into());
    }
    let raw_body = response
        .text()
        .map_err(|err| format!("Failed to read response text: {}", err))?;

    let body = raw_body.trim();
    // let body = "roygbv";
    // println!("Body: {:?}", body);

    let moves: Vec<u32> = format!("r{}", body)
        .chars()
        .map(|c| Moves::from_char(c).map(|m| m as u32))
        .collect::<Result<_, _>>()?;
    // diff = (b - a + 5)mod6 + 1
    let mut i = 0;
    let mut cost = 0;
    while i < moves.len() - 1 {
        let val = (moves[i + 1] + 5 - moves[i]) % 6 + 1; // since calculation happens left to
        // right and substraction is u32 causes overflow so add 5 before subracting
        // println!("{}",val);
        cost += val;
        i += 1;
    }
    println!("{}", cost);
    
    // let body = "vrvbvg";
    let mut dist: u32 = (6 * body.len()).try_into().unwrap();
    let smallest_non_zero = body
        .chars()
        .map(|c| Moves::from_char(c).unwrap() as u32) // or your existing mapping logic
        .filter(|&n| n != 0)
        .min();

    println!("smallest: {}", smallest_non_zero.unwrap());
    dist -= 6 - smallest_non_zero.unwrap();
    println!("final answer: {}", dist);
    Ok(())
}

use anyhow;
use std::time::Duration;

const MAX_REP: u32 = 3;

pub fn get_pace() -> Result<Duration, anyhow::Error> {
    for _i in 0..MAX_REP {
        println!("Runner zone 2 pace (in minutes per km) : ");
        let mut input = String::with_capacity(64);
        std::io::stdin()
            .read_line(&mut input)
            .expect("Input could not be read");

        match parse_mm_ss(&input) {
            Ok(pace) => return Ok(pace),
            Err(error) => println!("{error:?}"),
        }
    }
    println!("Too many problems, bailing...");
    return Err(anyhow::anyhow!("Chair/keyboard interface failure"));
}

pub fn get_weight() -> Result<u32, anyhow::Error> {
    for _i in 0..MAX_REP {
        println!("Runner weight (in kg) : ");
        let mut input = String::with_capacity(64);
        std::io::stdin()
            .read_line(&mut input)
            .expect("Input could not be read");

        match input.trim().parse::<u32>() {
            Ok(weight) => return Ok(weight),
            Err(error) => println!("{error:?}"),
        }
    }
    println!("Too many problems, bailing...");
    return Err(anyhow::anyhow!("Chair/keyboard interface failure"));
}

fn parse_mm_ss(s: &str) -> Result<Duration, String> {
    let (min_s, sec_s) = s
        .trim()
        .split_once(':')
        .ok_or_else(|| "expected format mm:ss".to_string())?;
    let minutes: u64 = min_s.parse().map_err(|_| "invalid minutes".to_string())?;
    let seconds: u64 = sec_s.parse().map_err(|_| "invalid seconds".to_string())?;
    if seconds >= 60 {
        return Err("seconds must be < 60".to_string());
    }
    let total = minutes
        .checked_mul(60)
        .and_then(|m| m.checked_add(seconds))
        .ok_or_else(|| "duration too large".to_string())?;
    Ok(Duration::from_secs(total))
}

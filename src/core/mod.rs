use libm::{atan, cos, sin};
use std::time::Duration;

use crate::path::Path;

const ECOR: f64 = 1.04;
const GRAVITATIONAL_ACCELERATION: f64 = 9.81;

pub fn compute_trail(weight_kg: u32, pace: Duration, path: Path) {
    let pace_str = format!("{}:{:02}", pace.as_secs() / 60, pace.as_secs() % 60);
    let trail_length_km = path.climb.length_meters / 1000;
    println!(
        "Computing the time to complete the {trail_length_km}k trail for running pace {pace_str}"
    );
    let speed_kmph = 3600.0 / pace.as_secs() as f64;
    println!("Flat Speed is {speed_kmph} km/h");
    let speed_mps = speed_kmph / 3.6;
    println!("Flat Speed is {speed_mps} m/s");
    let power_base_w = speed_mps * ECOR * weight_kg as f64;
    println!("Base Power is {power_base_w} W");
    let theta_rad = atan(path.climb.slope_percents as f64 / 100.0);
    let theta_deg = theta_rad.to_degrees();
    println!("Climb angle is {theta_deg}°");

    let delta_alt_meters =
        path.climb.length_meters as f64 * path.climb.slope_percents as f64 / 100 as f64;
    let vertical_time = Duration::from_secs_f64(
        GRAVITATIONAL_ACCELERATION * delta_alt_meters * weight_kg as f64 / power_base_w,
    );
    let vertical_time_min = vertical_time.as_secs_f64() / 60.0;
    println!("Climbing time is {vertical_time_min} minutes");
    // let horizontal_time =
    // Duration::from_secs_f64(path.climb.length_meters as f64 * cos(theta_rad) / speed_mps);
    let horizontal_time = Duration::from_secs_f64(path.climb.length_meters as f64 / speed_mps);
    let horizontal_time_min = horizontal_time.as_secs_f64() / 60.0;
    let total_time_min = vertical_time_min + horizontal_time_min;
    println!("Running time is {total_time_min} minutes");
}

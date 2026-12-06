//! Part 2: Fort, Hunting & Shooting.
//!
//! Every function below is a skeleton: it compiles and returns a harmless default so the
//! other parts can build against it. Replace the body with your own code. Keep the
//! signature unless your team and instructor agree to change it.

use crate::types::{GameState, TurnChoice};
use std::time::Instant;

/// Shows the right turn menu (fort or no fort), settles a valid, affordable choice, flips
/// `fort_available_next_turn`, and returns the choice.
///
/// Skeleton returns `TurnChoice::Continue`.
/// Maps numeric menu input to a `TurnChoice` based on fort availability.
///
/// # Parameters
/// - `fort_available`: Whether stopping at a fort is offered on this turn.
/// - `choice_num`: Numeric selection entered by the player.
///
/// # Returns
/// - When `fort_available` is `false`: `1.0` -> `TurnChoice::Hunt`, anything else -> `TurnChoice::Continue`.
/// - When `fort_available` is `true`: `1.0` -> `TurnChoice::StopAtFort`, `2.0` -> `TurnChoice::Hunt`,
///   anything else -> `TurnChoice::Continue`.
fn parse_turn_choice(fort_available: bool, choice_num: f64) -> TurnChoice {
    if !fort_available {
        if choice_num == 1.0 {
            TurnChoice::Hunt
        } else {
            TurnChoice::Continue
        }
    } else if choice_num == 1.0 {
        TurnChoice::StopAtFort
    } else if choice_num == 2.0 {
        TurnChoice::Hunt
    } else {
        TurnChoice::Continue
    }
}

/// Shows the appropriate turn menu (fort or no fort), enforces the 40-bullet hunting gate,
/// flips `state.fort_available_next_turn`, and returns the settled `TurnChoice`.
///
/// # Parameters
/// - `state`: Mutable reference to the shared `GameState`.
///
/// # Returns
/// The validated `TurnChoice` (`StopAtFort`, `Hunt`, or `Continue`) for this turn.
pub fn turn_menu(state: &mut GameState) -> TurnChoice {
    let choice = loop {
        let num = if !state.fort_available_next_turn {
            println!("DO YOU WANT TO (1) HUNT, OR (2) CONTINUE");
            crate::io::ask_number("")
        } else {
            print!("DO YOU WANT TO (1) STOP AT THE NEXT FORT, ");
            print!("(2) HUNT, OR (3) CONTINUE");
            crate::io::ask_number("")
        };

        let resolved = parse_turn_choice(state.fort_available_next_turn, num);

        if resolved == TurnChoice::Hunt && state.bullets < 40.0 {
            println!("TOUGH---YOU NEED MORE BULLETS TO GO HUNTING");
            continue;
        }

        break resolved;
    };

    state.fort_available_next_turn = !state.fort_available_next_turn;
    choice
}

/// Fort purchases at the worse 2:3 exchange rate; stopping costs 45 miles.
///
/// Skeleton does nothing.
/// Applies a single fort purchase attempt to `GameState` at the 2:3 exchange rate.
///
/// # Parameters
/// - `state`: Mutable reference to the shared `GameState`.
/// - `item_index`: `0` = food, `1` = ammunition, `2` = clothing, `3` = misc. supplies.
/// - `spend`: Dollar amount entered by the player.
///
/// # Preconditions
/// - `item_index` is in `0..=3`.
fn apply_fort_item_spend(state: &mut GameState, item_index: usize, spend: f64) {
    if spend < 0.0 {
        return;
    }

    if state.cash - spend < 0.0 {
        println!("YOU DON'T HAVE THAT MUCH--KEEP YOUR SPENDING DOWN");
        println!("YOU MISS YOUR CHANCE TO SPEND ON THAT ITEM");
        return;
    }

    state.cash -= spend;
    let two_thirds = 2.0 / 3.0;
    match item_index {
        0 => state.food += spend * two_thirds,
        1 => state.bullets += spend * two_thirds * 50.0,
        2 => state.clothing += spend * two_thirds,
        3 => state.misc_supplies += spend * two_thirds,
        _ => {}
    }
}

/// Prompts the player to spend cash on food, ammunition, clothing, and misc. supplies
/// at the fort's 2:3 exchange rate, then deducts 45 miles for stopping at the fort.
///
/// # Parameters
/// - `state`: Mutable reference to the shared `GameState`.
pub fn fort_purchases(state: &mut GameState) {
    println!("ENTER WHAT YOU WISH TO SPEND ON THE FOLLOWING");

    let items = ["FOOD", "AMMUNITION", "CLOTHING", "MISC. SUPPLIES"];
    for (idx, label) in items.iter().enumerate() {
        let spend = crate::io::ask_number(label);
        apply_fort_item_spend(state, idx, spend);
    }

    state.mileage -= 45.0;
}

/// Hunting: bullet check, 45 miles, shooting challenge, then `resolve_hunt_outcome`.
///
/// Skeleton does nothing.
pub fn go_hunting(state: &mut GameState) {
    if state.bullets < 40.0 {
        println!("TOUGH---YOU NEED MORE BULLETS TO GO HUNTING");
        return;
    }

    state.mileage -= 45.0;
    let score = shooting_challenge(state.skill_level);
    resolve_hunt_outcome(score, state);
}

/// The timed "type the word" challenge. Returns the response score: lower is faster, and
/// 9 means the wrong word was typed. Also called from Parts 3 and 4.
///
/// Skeleton returns 2.0 (a middling response) without prompting.
pub fn shooting_challenge(skill_level: f64) -> f64 {
    let words = ["BANG", "BLAM", "POW", "WHAM"];
    let index = ((crate::rng::rnd() * words.len() as f64) as usize).min(words.len() - 1);
    let target = words[index];

    println!("TYPE {}", target);
    let start = Instant::now();
    let response = crate::io::ask("");
    let elapsed = start.elapsed().as_secs_f64();

    if response != target {
        9.0
    } else {
        (elapsed - (skill_level - 1.0)).max(0.0)
    }
}

/// Turns a response score into a hunt result: food gained, bullets spent, or a miss.
///
/// Skeleton does nothing.
/// Resolves a hunt outcome given deterministic random draws (`r1`, `r2`) in `[0.0, 1.0)`.
///
/// # Parameters
/// - `score`: Response score from `shooting_challenge`.
/// - `state`: Mutable reference to the shared `GameState`.
/// - `r1`: First uniform random value in `[0.0, 1.0)`.
/// - `r2`: Second uniform random value in `[0.0, 1.0)`.
fn resolve_hunt_outcome_with_rolls(score: f64, state: &mut GameState, r1: f64, r2: f64) {
    if score <= 1.0 {
        println!("RIGHT BETWEEN THE EYES---YOU GOT A BIG ONE!!!!");
        println!("FULL BELLIES TONIGHT!");
        state.food += 52.0 + r1 * 6.0;
        state.bullets -= 10.0 + r2 * 4.0;
    } else if 100.0 * r1 < 13.0 * score {
        println!("YOU MISSED---AND YOUR DINNER GOT AWAY.....");
    } else {
        println!("NICE SHOT--RIGHT ON TARGET--GOOD EATIN' TONIGHT!!");
        state.food += (48.0 - 2.0 * score).max(0.0);
        state.bullets -= 10.0 + 3.0 * score;
    }
}

/// Translates a `shooting_challenge` score into food gained, bullets spent, or a miss.
///
/// # Parameters
/// - `score`: Response score returned by `shooting_challenge`.
/// - `state`: Mutable reference to the shared `GameState`.
pub fn resolve_hunt_outcome(score: f64, state: &mut GameState) {
    let r1 = crate::rng::rnd();
    let r2 = crate::rng::rnd();
    resolve_hunt_outcome_with_rolls(score, state, r1, r2);
}

fn evaluate_shooting_response(target: &str, response: &str, elapsed: f64, skill_level: f64) -> f64 {
    if response != target {
        9.0
    } else {
        (elapsed - (skill_level - 1.0)).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_state(bullets: f64, mileage: f64, skill_level: f64) -> GameState {
        GameState {
            skill_level,
            bullets,
            food: 200.0,
            mileage,
            cash: 300.0,
            clothing: 100.0,
            misc_supplies: 50.0,
            ..GameState::default()
        }
    }

    #[test]
    fn test_shooting_normal_inputs() {
        let baseline = evaluate_shooting_response("BANG", "BANG", 0.85, 1.0);
        println!(
            "Normal exact match (skill 1.0, 0.85s) -> score: {}",
            baseline
        );
        assert!((baseline - 0.85).abs() < 1e-6);

        let skilled = evaluate_shooting_response("POW", "POW", 2.5, 2.0);
        println!("Normal exact match (skill 2.0, 2.5s) -> score: {}", skilled);
        assert!((skilled - 1.5).abs() < 1e-6);
    }

    #[test]
    fn test_shooting_and_hunting_boundary_inputs() {
        // Boundary: 39.0 bullets (1 below 40.0 minimum) must block hunting and preserve state
        let mut state_39 = sample_state(39.0, 500.0, 2.0);
        go_hunting(&mut state_39);
        println!(
            "Boundary 39.0 bullets -> mileage: {}, bullets: {}",
            state_39.mileage, state_39.bullets
        );
        assert_eq!(state_39.mileage, 500.0);
        assert_eq!(state_39.bullets, 39.0);

        // Boundary: 39.9 bullets (just below 40.0) must also block hunting
        let mut state_39_9 = sample_state(39.9, 500.0, 2.0);
        go_hunting(&mut state_39_9);
        println!(
            "Boundary 39.9 bullets -> mileage: {}, bullets: {}",
            state_39_9.mileage, state_39_9.bullets
        );
        assert_eq!(state_39_9.mileage, 500.0);
        assert_eq!(state_39_9.bullets, 39.9);

        // Boundary: high skill level clamps score at 0.0 instead of going negative
        let clamped = evaluate_shooting_response("BLAM", "BLAM", 1.2, 3.0);
        println!(
            "Boundary skill clamp (skill 3.0, 1.2s) -> score: {}",
            clamped
        );
        assert_eq!(clamped, 0.0);
    }

    #[test]
    fn test_shooting_invalid_inputs() {
        let typo = evaluate_shooting_response("BANG", "BNG", 0.5, 3.0);
        println!("Invalid typo ('BNG' vs 'BANG') -> score: {}", typo);
        assert_eq!(typo, 9.0);

        let wrong_case = evaluate_shooting_response("BANG", "bang", 0.5, 3.0);
        println!(
            "Invalid lowercase ('bang' vs 'BANG') -> score: {}",
            wrong_case
        );
        assert_eq!(wrong_case, 9.0);

        let empty = evaluate_shooting_response("WHAM", "", 0.4, 2.0);
        println!("Invalid empty input ('' vs 'WHAM') -> score: {}", empty);
        assert_eq!(empty, 9.0);
    }
    #[test]
    fn test_turn_choice_parsing_normal_and_boundary() {
        assert_eq!(parse_turn_choice(false, 1.0), TurnChoice::Hunt);
        assert_eq!(parse_turn_choice(false, 2.0), TurnChoice::Continue);
        assert_eq!(parse_turn_choice(false, 0.0), TurnChoice::Continue);
        assert_eq!(parse_turn_choice(false, 3.0), TurnChoice::Continue);

        assert_eq!(parse_turn_choice(true, 1.0), TurnChoice::StopAtFort);
        assert_eq!(parse_turn_choice(true, 2.0), TurnChoice::Hunt);
        assert_eq!(parse_turn_choice(true, 3.0), TurnChoice::Continue);
        assert_eq!(parse_turn_choice(true, -1.0), TurnChoice::Continue);
    }

    #[test]
    fn test_fort_item_spend_normal_boundary_and_invalid() {
        let mut state = sample_state(50.0, 200.0, 1.0);

        apply_fort_item_spend(&mut state, 0, 30.0);
        assert!((state.cash - 270.0).abs() < 1e-6);
        assert!((state.food - 220.0).abs() < 1e-6);

        apply_fort_item_spend(&mut state, 1, 30.0);
        assert!((state.cash - 240.0).abs() < 1e-6);
        assert!((state.bullets - 1050.0).abs() < 1e-6);

        apply_fort_item_spend(&mut state, 2, -15.0);
        assert!((state.cash - 240.0).abs() < 1e-6);
        assert!((state.clothing - 100.0).abs() < 1e-6);

        apply_fort_item_spend(&mut state, 3, 241.0);
        assert!((state.cash - 240.0).abs() < 1e-6);
        assert!((state.misc_supplies - 50.0).abs() < 1e-6);

        apply_fort_item_spend(&mut state, 3, 240.0);
        assert!(state.cash.abs() < 1e-6);
        assert!((state.misc_supplies - 210.0).abs() < 1e-6);
    }

    #[test]
    fn test_resolve_hunt_outcome_all_three_tiers() {
        let mut big = sample_state(100.0, 200.0, 1.0);
        resolve_hunt_outcome_with_rolls(1.0, &mut big, 0.5, 0.25);
        assert!((big.food - 255.0).abs() < 1e-6);
        assert!((big.bullets - 89.0).abs() < 1e-6);

        let mut miss = sample_state(100.0, 200.0, 1.0);
        resolve_hunt_outcome_with_rolls(3.0, &mut miss, 0.10, 0.5);
        assert_eq!(miss.food, 200.0);
        assert_eq!(miss.bullets, 100.0);

        let mut hit = sample_state(100.0, 200.0, 1.0);
        resolve_hunt_outcome_with_rolls(3.0, &mut hit, 0.80, 0.5);
        assert!((hit.food - 242.0).abs() < 1e-6);
        assert!((hit.bullets - 81.0).abs() < 1e-6);
    }
}

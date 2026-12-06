//! Part 3: Travel Decisions.
//!
//! Each turn: the eating choice, the daily mileage, and the rider encounter.
//! other parts can build against it. Replace the body with your own code. Keep the
//! signature unless your team and instructor agree to change it.

use crate::types::{EatingLevel, GameOver, GameState};

/// What the riders *look* like. The truth can differ (see `resolve_rider_encounter`).
/// This type belongs to Part 3 alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hostility {
    Hostile,
    Friendly,
}

/// Asks how well to eat, re-asking until the choice is valid and affordable. Returns the
/// level settled on. Returns `Err(GameOver::Starved)` when food is below 13.
pub fn choose_eating_level(state: &mut GameState) -> Result<EatingLevel, GameOver> {
    if state.food < 13.0 {
        return Err(GameOver::Starved);
    }
    loop {
        let n = crate::io::ask_number("DO YOU WANT TO EAT (1) POORLY (2) MODERATELY\nOR (3) WELL");
        let level = if n == 1.0 {
            EatingLevel::Poor
        } else if n == 2.0 {
            EatingLevel::Moderate
        } else if n == 3.0 {
            EatingLevel::Well
        } else {
            continue;
        };
        if consume_food(state, level).is_ok() {
            state.last_eating_level = level;
            return Ok(level);
        }
        println!("YOU CAN'T EAT THAT WELL");
    }
}
/// Deducts the food cost of an eating level if it can be afforded. `Err(())` means it
/// could not be afforded and nothing changed.
pub fn consume_food(state: &mut GameState, level: EatingLevel) -> Result<(), ()> {
    let cost = match level {
        EatingLevel::Poor => 13.0,
        EatingLevel::Moderate => 18.0,
        EatingLevel::Well => 23.0,
    };
    if state.food < cost {
        return Err(());
    }
    state.food -= cost;
    Ok(())
}

/// Adds this turn's travel distance to `mileage`.
pub fn calculate_daily_mileage(state: &mut GameState) {
    state.mileage += mileage_gain(state.oxen_spend, crate::rng::rnd())
}
/// Miles for one turn: 200 + (oxen_spend - 220) / 3 + 10 * roll.
fn mileage_gain(oxen_spend: f64, roll: f64) -> f64 {
    200.0 + (oxen_spend - 220.0) / 3.0 + 10.0 * roll
}
/// Rolls whether riders appear this turn. `None` means no encounter; otherwise returns
/// how the riders look.
/// Returns None when the roll fails (no riders this turn).
pub fn rider_encounter_roll(mileage: f64) -> Option<Hostility> {
    let x = (mileage / 100.0 - 4.0).powi(2);
    let threshold = (x + 72.0) / (x + 12.0) - 1.0;
    if crate::rng::rnd() * 10.0 > threshold {
        return None;
    }
    print!("RIDERS AHEAD. THEY ");
    if crate::rng::rnd() < 0.8 {
        println!("LOOK HOSTILE");
        Some(Hostility::Hostile)
    } else {
        println!("DON'T LOOK HOSTILE");
        Some(Hostility::Friendly)
    }
}

/// Plays out the rider encounter: tactic menu, outcome, losses. Returns
/// `Err(GameOver::RiderMassacre)` if the bullets run out against hostile riders.
pub fn resolve_rider_encounter(state: &mut GameState, looks: Hostility) -> Result<(), GameOver> {
    let mut hostile = looks == Hostility::Hostile;
    if crate::rng::rnd() < 0.2 {
        hostile = !hostile;
    }
    let tactic = loop {
        let n =
            crate::io::ask_number("TACTICS \n(1) RUN (2) ATTACK (3) CONTINUE (4) CIRCLE WAGONS");
        if n == 1.0 || n == 2.0 || n == 3.0 || n == 4.0 {
            break n;
        }
    };
    match (hostile, tactic as u32) {
        (true, 1) => {
            state.mileage += 20.0;
            state.misc_supplies -= 15.0;
            state.bullets -= 150.0;
            state.oxen_spend -= 40.0;
        }
        (true, 2) => {
            let score = crate::fort_hunting::shooting_challenge(state.skill_level);
            state.bullets -= 80.0 + 40.0 * score;
            shooting_outcome(state, score);
        }
        (true, 3) => {
            if crate::rng::rnd() < 0.2 {
                println!("THEY DID NOT ATTACK");
                return Ok(());
            } else {
                state.bullets -= 150.0;
                state.misc_supplies -= 15.0;
            }
        }
        (true, 4) => {
            let score = crate::fort_hunting::shooting_challenge(state.skill_level);
            state.bullets -= 80.0 + 30.0 * score;
            state.mileage -= 25.0;
            shooting_outcome(state, score);
        }
        (false, 1) => {
            state.oxen_spend -= 10.0;
            state.mileage += 15.0;
        }
        (false, 2) => {
            state.bullets -= 100.0;
            state.mileage -= 5.0;
        }
        (false, 3) => {}
        (false, 4) => {
            state.mileage -= 20.0;
        }
        _ => {}
    }
    if hostile {
        println!("RIDERS WERE HOSTILE--CHECK FOR LOSSES");
        if state.bullets < 0.0 {
            println!("YOU RAN OUT OF BULLETS AND GOT MASSACRED BY THE RIDERS");
            return Err(GameOver::RiderMassacre);
        }
    } else {
        println!("RIDERS WERE FRIENDLY, BUT CHECK FOR POSSIBLE LOSSES");
    }
    Ok(())
}
/// Prints the result of a shot; a score over 4 also sets injury_pending.
fn shooting_outcome(state: &mut GameState, score: f64) {
    if score <= 1.0 {
        println!("NICE SHOOTING---YOU DROVE THEM OFF");
    } else if score > 4.0 {
        println!("LOUSY SHOT---YOU GOT KNIFED");
        state.injury_pending = true;
        println!("YOU HAVE TO SEE OL' DOC BLANCHARD");
    } else {
        println!("KINDA SLOW WITH YOUR COLT .45");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cannot_afford_well() {
        let mut state = GameState {
            food: 20.0,
            ..Default::default()
        };
        assert_eq!(consume_food(&mut state, EatingLevel::Well), Err(()));
        assert_eq!(state.food, 20.0);
    }
    #[test]
    fn can_afford_moderate() {
        let mut state = GameState {
            food: 30.0,
            ..Default::default()
        };
        assert_eq!(consume_food(&mut state, EatingLevel::Moderate), Ok(()));
        assert_eq!(state.food, 12.0)
    }
    #[test]
    fn mileage_gain_test() {
        assert_eq!(mileage_gain(280.0, 0.5), 225.0);
    }
    #[test]
    fn mileage_gain_negative_output() {
        assert_eq!(mileage_gain(190.0, 0.0), 190.0);
    }
    #[test]
    fn daily_mileage_test() {
        let mut state = GameState {
            mileage: 100.0,
            oxen_spend: 280.0,
            ..Default::default()
        };

        calculate_daily_mileage(&mut state);
        assert!(state.mileage >= 320.0 && state.mileage < 330.0);
    }

    #[test]
    fn starved_check() {
        let mut state = GameState {
            food: 12.0,
            ..Default::default()
        };
        assert_eq!(choose_eating_level(&mut state), Err(GameOver::Starved));
    }
}

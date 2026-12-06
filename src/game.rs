use crate::events;
use crate::fort_hunting;
use crate::setup;
use crate::travel;
use crate::types::{GameOver, GameState, TurnChoice};

// Handles the game's turn loop.
//
// This module is the only place that knows the order that things will happen.

// Make sure to include the required files

// One full turn. Any `Err` ends the game.
// One full turn. Any Err ends the game.
fn play_turn(state: &mut GameState) -> Result<(), GameOver> {
    // Clean up the state (set everything to 0 if negative)

    // Apply doctor's bill
    setup::apply_doctor_bill(state)?;

    // Print the current status
    setup::print_status_table(state);

    // Get the new turn choice, then run that choice
    match fort_hunting::turn_menu(state) {
        TurnChoice::StopAtFort => fort_hunting::fort_purchases(state),
        TurnChoice::Hunt => fort_hunting::go_hunting(state),
        TurnChoice::Continue => {}
    }

    let level = travel::choose_eating_level(state)?;
    state.last_eating_level = level;
    travel::calculate_daily_mileage(state);
    if let Some(looks) = travel::rider_encounter_roll(state.mileage) {
        travel::resolve_rider_encounter(state, looks)?;
    }
    let event = events::roll_random_event();
    events::apply_event(state, event)?;
    events::cross_mountains(state)?;

    // Get the new eating level
    // Calculate mileage for this turn

    // Handle the rider encounter possibility

    // Check for random event and apply event if needed

    // Cross the mountains

    Ok(())
}

// Plays one whole game.
pub fn run() {
    // Needs to show the instructions, get the shooting skill,
    // starting purchases, then the game loop, running each turn

    // It should run a new turn until either a game over is encountered, or mileage has reached 2040
    // Shooting skill
    let skill_level = setup::get_shooting_skill_level();

    // Purchase starting supplies
    let mut state = setup::purchase_supplies(skill_level);
    loop {
        if let Err(cause) = play_turn(&mut state) {
            events::resolve_ending(&mut state, cause);
            return;
        }
        if state.mileage >= 2040.0 {
            events::arrive_at_oregon_city(&mut state);
            return;
        }
        if let Err(cause) = setup::advance_turn_date(&mut state) {
            events::resolve_ending(&mut state, cause);
            return;
        }
    }
}

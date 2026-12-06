use crate::setup;
use crate::types::{GameOver, GameState};
// Handles the game's turn loop.
//
// This module is the only place that knows the order that things will happen.

// Make sure to include the required files

// One full turn. Any `Err` ends the game.
fn play_turn(state: &mut GameState) -> Result<(), GameOver> {
    // Clean up the state (set everything to 0 if negative)
     // Apply doctor's bill
    setup::apply_doctor_bill(state)?;

    // Print the current status
    setup::print_status_table(state);

    // Get the new turn choice, then run that choice
    // Get the new eating level
crate::travel::choose_eating_level(state) ?;
    // Calculate mileage for this turn
crate::travel::calculate_daily_mileage(state) ;
    // Handle the rider encounter possibility
if let Some (looks) = crate::travel::rider_encounter_roll(state.mileage) {
crate::travel::resolve_rider_encounter(state,looks)?;
}   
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

    // LOOP
loop { 
    if let Err(cause) = play_turn(&mut state) {
        crate::events::resolve_ending(&state, cause);
        return;
     }
     if state.mileage >= 2040.0 {
         crate::events::arrive_at_oregon_city(&mut state);
     }
     if let Err(cause) = setup::advance_turn_date(&mut state) {
         crate::events::resolve_ending(&state, cause);
         return;
     }
}
    //    IF Err(cause) <-- play_turn(REF MUT state) THEN
    //        resolve_ending(REF state, cause)
    //        RETURN
    //    IF state.milage GREATER OR EQUAL TO 2040 THEN
    //        arrive_at_oregon_city(REF MUT state)
  
    //    IF Err(cause) <-- advance_turn_date(REF MUT state) THEN
    //        resolve_ending(REF state, cause)
    //        RETURN

}

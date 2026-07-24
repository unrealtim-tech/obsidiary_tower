use std::io;

// Tracks why the player left the tower, so the final message can report the right ending.
enum Outcome {
    Escaped,
    Died,
    Fled,
}

fn main() {
    let mut player_hp: i32 = 100;
    let player_damage: i32 = 25;
    let enemy_damage: i32 = 15;

    let floors: i32 = 10;

    // Inititalize outcome with escaped
    let mut outcome = Outcome::Escaped;

    // Going through the floors, one floor at a time
    'floors: for floor in 1..=floors {
        let mut enemy_hp: i32 = 100;
        println!("\n--- Floor {floor} ---");
        println!("A tower guardian blocks your path.");

        // whole loop for each player turns depending on player or enemy hp
        while player_hp > 0 && enemy_hp > 0 {
            // Inner `loop`: handles one turn. It repeats via `continue` on invalid input
            // (so a bad action doesn't cost a turn) and exits via `break` once a valid
            // action has been resolved.
            'player_turns: loop {
                println!("HP - you: {player_hp}, enemy: {enemy_hp}");
                println!("Choose an action: attack / flee");

                let mut player_input = String::new();
                io::stdin()
                    .read_line(&mut player_input)
                    .expect("Failed to read line");

                match player_input.trim() {
                    "attack" => {
                        enemy_hp = (enemy_hp - player_damage).max(0);
                        println!("You strike the guardian for {player_damage} damage.");
                        break 'player_turns;
                    }
                    "flee" => {
                        println!("You break away and flee the tower.");
                        outcome = Outcome::Fled;
                        break 'floors;
                    }
                    _ => {
                        println!("Invalid action, try again.");
                        continue;
                    }
                }
            }

            // The guardian only gets to hit back if the player's attack didn't finish it.
            if enemy_hp > 0 {
                player_hp = (player_hp - enemy_damage).max(0);
                println!("The guardian retaliates for {enemy_damage} damage.");
            }
        }

        // Outcome evaluation for this floor: did the player die, or is it safe to
        // continue on to the next floor?
        if player_hp == 0 {
            outcome = Outcome::Died;
            break 'floors;
        } else {
            println!("Floor {floor} cleared!");
        }
    }

    // Final report: exactly one of these three endings applies.
    if matches!(outcome, Outcome::Escaped) {
        println!("\nYou reach the top and escape the Obsidian Tower!");
    } else if matches!(outcome, Outcome::Died) {
        println!("\nYou have fallen inside the Obsidian Tower.");
    } else {
        println!("\nYou fled the Obsidian Tower, alive but empty-handed.");
    }
}

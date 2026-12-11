use inquire::{Confirm, Select};
use owo_colors::OwoColorize;

use rpsls_core::{Game, GameStatus, HandSign};

mod formatter;

fn main() -> Result<(), inquire::InquireError> {
    println!(
        "\n{}",
        "Welcome to Rock Paper Scissors Lizard Spock !".bold()
    );
    println!("You will play against the computer.");
    println!("The first player to win 3 rounds wins the game.");
    println!("Good luck !\n");

    let mut game = Game::new();

    loop {
        let picked_sign = Select::new("Pick a sign:", HandSign::ALL.to_vec()).prompt()?;
        let round = game.play(picked_sign);
        println!("\n{}", formatter::round(&round));
        println!("{}", formatter::game_score(&game));

        if let GameStatus::Over(winner) = game.status() {
            println!("{}\n", formatter::over(&winner));

            if Confirm::new("Play again?").with_default(true).prompt()? {
                game = Game::new();
            } else {
                break;
            }
        }
    }
    Ok(())
}

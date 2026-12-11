use rpsls_core::{Game, GameStatus, HandSign, Player, PlayerKind, Round};

fn get_player_name(player: &Player) -> String {
    match player.kind {
        PlayerKind::Human => "You".to_string(),
        PlayerKind::Computer => "The computer".to_string(),
    }
}

fn print_round(round: &Round) {
    match round {
        Round::Unplayed => {
            println!("The round was not played, the game is already over.")
        }
        Round::Draw(sign) => println!("{} vs {}... It's a draw !", sign, sign),
        Round::Win(winner, winner_sign, looser_sign) => println!(
            "{} {} {}... {} wins !",
            winner_sign,
            winner_sign.beats(*looser_sign).unwrap(),
            looser_sign,
            get_player_name(winner)
        ),
    }
}

fn main() {
    let mut game = Game::new();
    let mut is_over = false;

    while !is_over {
        let round = game.new_round(HandSign::Spock);
        print_round(&round);
        if let GameStatus::Over(winner) = game.status() {
            println!("{} wins the game !", get_player_name(&winner));
            is_over = true;
        }
    }
}

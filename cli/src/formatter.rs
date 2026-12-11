use owo_colors::OwoColorize;
use rpsls_core::{Game, HandSign, Player, PlayerKind, Round, Verb};

pub fn player(player: &Player) -> String {
    let player_name = match player.kind {
        PlayerKind::Human => "You".to_string(),
        PlayerKind::Computer => "Computer".to_string(),
    };

    player_name.bold().to_string()
}

pub fn hand_sign(sign: &HandSign) -> String {
    sign.bright_cyan().to_string()
}

pub fn verb(verb: &Verb) -> String {
    verb.bright_yellow().to_string()
}

pub fn game_score(game: &Game) -> String {
    let score = game.score();
    format!(
        "{}: {} {} - {} {}\n",
        "Score".underline(),
        player(&game.players.0),
        score.0.bright_yellow(),
        score.1.bright_yellow(),
        player(&game.players.1),
    )
}

pub fn round(round: &Round) -> String {
    match round {
        Round::Unplayed => "The round was not played, the game is already over.".to_string(),
        Round::Draw(sign) => format!("You both chose {}... It's a draw!", hand_sign(sign)),
        Round::Win(winner, winner_sign, looser_sign) => format!(
            "\n{} {} {}... {} {}",
            hand_sign(winner_sign),
            verb(&winner_sign.beats(*looser_sign).unwrap()),
            hand_sign(looser_sign),
            player(winner),
            match winner.kind {
                PlayerKind::Human => "win!",
                PlayerKind::Computer => "wins!",
            }
        ),
    }
}

pub fn over(winner: &Player) -> String {
    let message = format!("{}", "wins the game!".bold());
    match winner.kind {
        PlayerKind::Human => format!("{} {}", player(winner), message.bright_green()),
        PlayerKind::Computer => {
            format!("{} {}", player(winner), message.bright_red())
        }
    }
}

mod core {
    use std::fmt::Display;

    use rand::RngExt;

    #[derive(Clone, Copy)]
    pub enum Player {
        Human,
        Computer,
    }

    impl Display for Player {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                Player::Human => write!(f, "You"),
                Player::Computer => write!(f, "Computer"),
            }
        }
    }

    #[derive(Clone, Copy)]
    pub enum HandSign {
        Rock,
        Paper,
        Scissors,
        Lizard,
        Spock,
    }

    impl Display for HandSign {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                HandSign::Rock => write!(f, "Rock"),
                HandSign::Paper => write!(f, "Paper"),
                HandSign::Scissors => write!(f, "Scissors"),
                HandSign::Lizard => write!(f, "Lizard"),
                HandSign::Spock => write!(f, "Spock"),
            }
        }
    }

    #[derive(Clone, Copy)]
    pub enum RoundResult {
        Unplayed,
        Draw(HandSign),
        Win(Player, HandSign, HandSign),
    }

    impl Display for RoundResult {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                RoundResult::Unplayed => {
                    write!(f, "The round was not played, the game is already over.")
                }
                RoundResult::Draw(sign) => write!(f, "{} vs {}... It's a draw !", sign, sign),
                RoundResult::Win(winner, winner_sign, looser_sign) => write!(
                    f,
                    "{} {} {}... {} wins !",
                    winner_sign,
                    get_hand_sign_action(winner_sign, looser_sign),
                    looser_sign,
                    winner
                ),
            }
        }
    }

    pub enum GameStatus {
        Running,
        Over(Player),
    }

    pub struct Game {
        rounds: Vec<RoundResult>,
    }

    impl Game {
        pub fn new() -> Self {
            Self { rounds: Vec::new() }
        }

        pub fn new_round(self: &mut Self, human_sign: HandSign) -> RoundResult {
            if let GameStatus::Over(_) = self.status() {
                return RoundResult::Unplayed;
            }

            let round: RoundResult;
            let computer_sign = get_random_sign();

            let diff =
                (get_hand_sign_value(&human_sign) + 5 - get_hand_sign_value(&computer_sign)) % 5;
            if diff == 0 {
                round = RoundResult::Draw(human_sign)
            } else if diff <= 2 {
                round = RoundResult::Win(Player::Human, human_sign, computer_sign)
            } else {
                round = RoundResult::Win(Player::Computer, computer_sign, human_sign)
            }

            self.rounds.push(round);

            round
        }

        pub fn status(self: &Self) -> GameStatus {
            let mut human_wins = 0;
            let mut computer_wins = 0;

            for round in self.rounds.iter() {
                if let RoundResult::Win(winner, _, _) = round {
                    match winner {
                        Player::Human => human_wins += 1,
                        Player::Computer => computer_wins += 1,
                    };
                }
            }

            if human_wins >= 3 {
                GameStatus::Over(Player::Human)
            } else if computer_wins >= 3 {
                GameStatus::Over(Player::Computer)
            } else {
                GameStatus::Running
            }
        }
    }

    fn get_random_sign() -> HandSign {
        match rand::rng().random_range(0..=4) {
            0 => HandSign::Rock,
            1 => HandSign::Paper,
            2 => HandSign::Scissors,
            3 => HandSign::Lizard,
            _ => HandSign::Spock,
        }
    }

    fn get_hand_sign_value(sign: &HandSign) -> u8 {
        match sign {
            // Circular order: each sign beats the 1 and 2 signs before it (mod 5)
            HandSign::Rock => 0,
            HandSign::Spock => 1,
            HandSign::Paper => 2,
            HandSign::Lizard => 3,
            HandSign::Scissors => 4,
        }
    }

    fn get_hand_sign_action(winner_sign: &HandSign, looser_sign: &HandSign) -> String {
        if matches!(winner_sign, HandSign::Scissors) && matches!(looser_sign, HandSign::Paper) {
            "cuts".to_string()
        } else if matches!(winner_sign, HandSign::Paper) && matches!(looser_sign, HandSign::Rock) {
            "covers".to_string()
        } else if matches!(winner_sign, HandSign::Rock)
            && matches!(looser_sign, HandSign::Lizard | HandSign::Scissors)
        {
            "crushes".to_string()
        } else if matches!(winner_sign, HandSign::Lizard) && matches!(looser_sign, HandSign::Spock)
        {
            "poisons".to_string()
        } else if matches!(winner_sign, HandSign::Spock)
            && matches!(looser_sign, HandSign::Scissors)
        {
            "smashes".to_string()
        } else if matches!(winner_sign, HandSign::Scissors)
            && matches!(looser_sign, HandSign::Lizard)
        {
            "decapitates".to_string()
        } else if matches!(winner_sign, HandSign::Lizard) && matches!(looser_sign, HandSign::Paper)
        {
            "eats".to_string()
        } else if matches!(winner_sign, HandSign::Paper) && matches!(looser_sign, HandSign::Spock) {
            "disproves".to_string()
        } else if matches!(winner_sign, HandSign::Spock) && matches!(looser_sign, HandSign::Rock) {
            "vaporizes".to_string()
        } else {
            // should never be called
            "loses to".to_string()
        }
    }
}

use core::{Game, GameStatus, HandSign};

fn main() {
    let mut game = Game::new();
    let mut is_over = false;

    while !is_over {
        println!("{}", game.new_round(HandSign::Spock));
        if let GameStatus::Over(winner) = game.status() {
            println!("{} wins the game !", winner);
            is_over = true;
        }
    }
}

use std::fmt::Display;

use rand::RngExt;

#[derive(Clone, Copy)]
pub enum PlayerKind {
    Human,
    Computer,
}

#[derive(Clone, Copy)]
pub struct Player {
    pub kind: PlayerKind,
}

#[derive(Clone, Copy)]
pub enum Verb {
    Cuts,
    Covers,
    Crushes,
    Poisons,
    Smashes,
    Decapitates,
    Eats,
    Disproves,
    Vaporizes,
}

impl Display for Verb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Verb::Cuts => write!(f, "cuts"),
            Verb::Covers => write!(f, "covers"),
            Verb::Crushes => write!(f, "crushes"),
            Verb::Poisons => write!(f, "poisons"),
            Verb::Smashes => write!(f, "smashes"),
            Verb::Decapitates => write!(f, "decapitates"),
            Verb::Eats => write!(f, "eats"),
            Verb::Disproves => write!(f, "disproves"),
            Verb::Vaporizes => write!(f, "vaporizes"),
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

impl HandSign {
    fn value(self) -> u8 {
        match self {
            // Circular order: each sign beats the 1 and 2 signs before it (mod 5)
            HandSign::Rock => 0,
            HandSign::Spock => 1,
            HandSign::Paper => 2,
            HandSign::Lizard => 3,
            HandSign::Scissors => 4,
        }
    }

    pub fn beats(self, other: HandSign) -> Option<Verb> {
        if matches!(self, HandSign::Scissors) && matches!(other, HandSign::Paper) {
            Some(Verb::Cuts)
        } else if matches!(self, HandSign::Paper) && matches!(other, HandSign::Rock) {
            Some(Verb::Covers)
        } else if matches!(self, HandSign::Rock)
            && matches!(other, HandSign::Lizard | HandSign::Scissors)
        {
            Some(Verb::Crushes)
        } else if matches!(self, HandSign::Lizard) && matches!(other, HandSign::Spock) {
            Some(Verb::Poisons)
        } else if matches!(self, HandSign::Spock) && matches!(other, HandSign::Scissors) {
            Some(Verb::Smashes)
        } else if matches!(self, HandSign::Scissors) && matches!(other, HandSign::Lizard) {
            Some(Verb::Decapitates)
        } else if matches!(self, HandSign::Lizard) && matches!(other, HandSign::Paper) {
            Some(Verb::Eats)
        } else if matches!(self, HandSign::Paper) && matches!(other, HandSign::Spock) {
            Some(Verb::Disproves)
        } else if matches!(self, HandSign::Spock) && matches!(other, HandSign::Rock) {
            Some(Verb::Vaporizes)
        } else {
            None
        }
    }

    pub fn iter() -> impl Iterator<Item = HandSign> {
        [
            HandSign::Rock,
            HandSign::Paper,
            HandSign::Scissors,
            HandSign::Lizard,
            HandSign::Spock,
        ]
        .iter()
        .copied()
    }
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
pub enum Round {
    Unplayed,
    Draw(HandSign),
    Win(Player, HandSign, HandSign),
}

pub enum GameStatus {
    Running,
    Over(Player),
}

pub struct Game {
    rounds: Vec<Round>,
    players: (Player, Player),
}

impl Game {
    pub fn new() -> Self {
        Self {
            rounds: Vec::new(),
            players: (
                Player {
                    kind: PlayerKind::Human,
                },
                Player {
                    kind: PlayerKind::Computer,
                },
            ),
        }
    }

    fn new_round(self: &mut Self, p1_sign: HandSign, p2_sign: HandSign) -> Round {
        if let GameStatus::Over(_) = self.status() {
            return Round::Unplayed;
        }

        let round: Round;

        let diff = (p1_sign.value() + 5 - p2_sign.value()) % 5;
        if diff == 0 {
            round = Round::Draw(p1_sign)
        } else if diff <= 2 {
            round = Round::Win(self.players.0, p1_sign, p2_sign)
        } else {
            round = Round::Win(self.players.1, p2_sign, p1_sign)
        }

        self.rounds.push(round);

        round
    }

    pub fn play(self: &mut Self, player_sign: HandSign) -> Round {
        let computer_sign = get_random_sign();
        self.new_round(player_sign, computer_sign)
    }

    pub fn status(self: &Self) -> GameStatus {
        let mut p1_wins = 0;
        let mut p2_wins = 0;

        for round in self.rounds.iter() {
            if let Round::Win(winner, _, _) = round {
                match winner.kind {
                    PlayerKind::Human => p1_wins += 1,
                    PlayerKind::Computer => p2_wins += 1,
                }
            }
        }

        if p1_wins >= 3 {
            GameStatus::Over(self.players.0)
        } else if p2_wins >= 3 {
            GameStatus::Over(self.players.1)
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

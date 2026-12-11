use std::io;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
};

use rpsls_core::{Game, GameStatus, HandSign, Player, PlayerKind, Round};

fn main() -> io::Result<()> {
    ratatui::run(|terminal| App::default().run(terminal))
}

#[derive(Debug, Default)]
pub struct App {
    selected_hand_sign: u8,
    exit: bool,
}

impl App {
    /// runs the application's main loop until the user quits
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    /// updates the application's state based on user input
    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            // it's important to check that the event is a key press event as
            // crossterm also emits key release and repeat events on Windows.
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Up => self.move_up(),
            KeyCode::Down => self.move_down(),
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn move_up(&mut self) {
        self.selected_hand_sign = if self.selected_hand_sign > 0 {
            self.selected_hand_sign - 1
        } else {
            HandSign::iter().count() as u8 - 1
        };
    }

    fn move_down(&mut self) {
        self.selected_hand_sign = (self.selected_hand_sign + 1) % HandSign::iter().count() as u8;
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(
            format!(
                " {} ",
                HandSign::iter()
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
            .bold(),
        );
        let instructions = Line::from(vec![
            " Navigate ".into(),
            "<Up>".blue().bold(),
            "/".into(),
            "<Down>".blue().bold(),
            " Validate ".into(),
            "<Enter> ".blue().bold(),
            " Quit ".into(),
            "<Q> ".blue().bold(),
        ]);
        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::THICK);

        let hand_sign_menu_items: Vec<Line> = HandSign::iter()
            .enumerate()
            .map(|(i, sign)| {
                if i == self.selected_hand_sign as usize {
                    Line::from(vec!["> ".yellow().bold(), sign.to_string().into()])
                } else {
                    Line::from(format!("  {}", sign))
                }
            })
            .collect();

        let hand_sign_menu = Text::from(hand_sign_menu_items);

        Paragraph::new(hand_sign_menu)
            .block(block)
            .render(area, buf);
    }
}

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

fn play_game() {
    let mut game = Game::new();
    let mut is_over = false;

    while !is_over {
        let round = game.play(HandSign::Spock);
        print_round(&round);
        if let GameStatus::Over(winner) = game.status() {
            println!("{} wins the game !", get_player_name(&winner));
            is_over = true;
        }
    }
}

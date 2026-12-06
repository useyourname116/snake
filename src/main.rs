use std::collections::VecDeque;

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode}
};


enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Coord {
    x: u8,
    y: u8,
}

struct Game {
    board_width: u8,
    board_height: u8,
    snake_coordinates: VecDeque<Coord>,
    snake_direction: Direction,
    food_coordinate: Coord,
    is_alive: bool,
}
impl Game {
    fn new(x_0: u8, y_0: u8) -> Self {
        let mut coordinates = VecDeque::new();
        coordinates.push_back(Coord { x: x_0, y: y_0 });

        Self {
            board_width: 8,
            board_height: 8,
            snake_coordinates: coordinates,
            snake_direction: Direction::Left,
            food_coordinate: Coord { x: 0, y: 0 },
            is_alive: true,
        }
    }

    pub fn tick(&mut self) {
        let head_coord = self.snake_coordinates.front().expect("snake can't be empty");
        let mut new_coord = *head_coord;
        match self.snake_direction {
            Direction::Up if head_coord.x > 1 => new_coord.x -= 1,
            Direction::Down if head_coord.x < self.board_height => new_coord.x += 1,
            Direction::Left if head_coord.y > 1 => new_coord.y -= 1,
            Direction::Right if head_coord.y < self.board_width => new_coord.y += 1,
            _ => {}, // invalid move; don't do anything
        };
        self.snake_coordinates.push_front(new_coord);

        self.snake_coordinates.pop_back();
    }

    pub fn print(&self) {
        for x in 0..self.board_height + 2 {
            for y in 0..self.board_width + 2 {
                match (x, y) {
                    (x, _) if x == 0 || x == self.board_height + 1 => print!("-"),
                    (_, y) if y == 0 || y == self.board_width + 1 => print!("|"),
                    (x, y) if self.snake_coordinates.contains(&Coord { x, y }) => print!("*"),
                    _ => print!(" "),
                }
            }

            println!()
        }
    }
}


fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut game = Game::new(2, 2);
    game.print();

    loop {
        enable_raw_mode();
        let event = event::read();
        disable_raw_mode();

        if let Event::Key(key) = event? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Left => game.snake_direction = Direction::Left,
                    KeyCode::Right => game.snake_direction = Direction::Right,
                    KeyCode::Up => game.snake_direction = Direction::Up,
                    KeyCode::Down => game.snake_direction = Direction::Down,
                    KeyCode::Char('Q' | 'q') => break,
                    _ => continue,
                }

                game.tick();
                game.print();
            }
        }
    }

    Ok(())
}

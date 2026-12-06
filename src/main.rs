use std::collections::VecDeque;

enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy)]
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
            Direction::Up => new_coord.x -= 1,
            Direction::Down => new_coord.x += 1,
            Direction::Left => new_coord.y -= 1,
            Direction::Right => new_coord.y += 1,
        };
        self.snake_coordinates.push_front(new_coord);

        self.snake_coordinates.pop_back();
    }

    pub fn print(self) {
        for coord in self.snake_coordinates {
            let Coord {x, y} = coord;
            println!("x: {x}, y: {y}");
        }
    }
}


fn main() {
    let mut game_state = Game::new(2, 2);

    game_state.tick();
    game_state.print();
}

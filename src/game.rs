use std::fmt::{Display, Formatter, Result};
use std::ops::{Index, BitXor};
use std::io::Write;
use rand::Rng;


pub const LIVE_CHAR: char = '▒';
pub const DEAD_CHAR: char = ' ';

pub const LIVE_REPR: char = 'x';
pub const DEAD_REPR: char = '.';


pub enum Renderer {
    Full,
    Dirty,
}


#[derive(Debug, Clone, PartialEq)]
pub struct Game {
    width:  usize,
    height: usize,
    cells:  Vec<bool>,
}


impl Index<(isize, isize)> for Game {
    type Output = bool;

    fn index(&self, i: (isize, isize)) -> &Self::Output {
        let (x, y): (isize, isize) = i;
        &self.cells[self.get_index(x, y)]
    }
}

impl Display for Game {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        for y in 0..self.height as isize {
            for x in 0..self.width as isize {
                if self[(x, y)] {
                    write!(f, "{}", LIVE_CHAR)?;
                } else {
                    write!(f, "{}", DEAD_CHAR)?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl BitXor<&Game> for &Game {
    type Output = Game;

    fn bitxor(self, rhs: &Game) -> Game {
        assert_eq!(self.width, rhs.width);
        assert_eq!(self.height, rhs.height);

        let mut game = Game::new(self.width, self.height);
        for idx in 0..self.cells.len() {
            game.cells[idx] = self.cells[idx] ^ rhs.cells[idx];
        }

        game
    }
}

impl Game {
    /*
     board is configured like monitors:
     - origin in top left
     - x axis as horizontal
     - y axis as vertical
     */

    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![false; width * height],
        }
    }

    pub fn from_visual(rows: &[&str]) -> Self {
        let height: usize = rows.len();
        let width: usize = rows[0].len();
        let mut game: Self = Self::new(width, height);

        game.place_actor((0, 0), rows);
        game
    }

    pub fn from_random(width: usize, height: usize, density: f64) -> Self {
        let mut game: Self = Self::new(width, height);
        let mut rng = rand::rng();

        for y in 0..height as isize {
            for x in 0..width as isize {
                if rng.random_bool(density) {
                    game.set(x, y);
                }
            }
        }

        game
    }

    pub fn place_actor(&mut self, loc: (isize, isize), rows: &[&str]) {
        for (y, row) in rows.iter().enumerate() {
            let y: isize = y as isize;
            for (x, ch) in row.chars().enumerate() {
                let x: isize = x as isize;
                // self.set_value(x+loc.0, y+loc.1, if ch == LIVE_REPR { true } else { false });
                match ch {
                    LIVE_REPR => self.set(x+loc.0, y+loc.1),
                    DEAD_REPR => self.unset(x+loc.0, y+loc.1),
                    _ => panic!("Invalid character: {}", ch),
                }
            }
        }
    }

    fn get_index(&self, x: isize, y: isize) -> usize {
        let x_wrap: usize = x.rem_euclid(self.width  as isize) as usize;
        let y_wrap: usize = y.rem_euclid(self.height as isize) as usize;
        y_wrap * self.width + x_wrap
    }

    fn set_value(&mut self, x: isize, y: isize, val: bool) {
        let idx: usize = self.get_index(x, y);
        self.cells[idx] = val;
    }

    pub fn set(&mut self, x: isize, y: isize) {
        self.set_value(x, y, true);
    }

    pub fn unset(&mut self, x: isize, y: isize) {
        self.set_value(x, y, false);
    }

    pub fn num_neighbors(&self, x: isize, y: isize) -> u8 {
        let mut count: u8 = 0;

        for y_offset in -1..=1isize {
            for x_offset in -1..=1isize {
                if x_offset == 0 && y_offset == 0 {
                    continue;
                }
                if self[(x + x_offset, y + y_offset)] {
                    count += 1;
                }
            }
        }

        count
    }

    fn live_cell_rules(&self, neighbors: u8) -> bool {
        let mut retval: bool = false;
        match neighbors {
            2 => retval = true,
            3 => retval = true,
            _ => (),
        }
        retval
    }

    fn dead_cell_rules(&self, neighbors: u8) -> bool {
        let mut retval: bool = false;
        match neighbors {
            3 => retval = true,
            _ => (),
        }
        retval
    }

    fn cell_step(&self, x: isize, y: isize) -> bool {
        let alive: bool = self[(x, y)];
        let neighbors: u8 = self.num_neighbors(x, y);

        if alive {
            self.live_cell_rules(neighbors)
        } else {
            self.dead_cell_rules(neighbors)
        }
    }

    fn get_next_board(&self) -> Self {
        let mut next = Game::new(self.width, self.height);
        for y in 0..self.height as isize {
            for x in 0..self.width as isize {
                let cell_next_state = self.cell_step(x, y);
                next.set_value(x, y, cell_next_state);
            }
        }
        next
    }

    pub fn step(&mut self) {
        *self = self.get_next_board();
    }

    pub fn start(&mut self, step_sleep: u64, renderer: Renderer, steps: isize) {
        print!("\x1b[?25l");  // hide cursor
        println!("\x1b[2J\x1b[H{}", self);

        let mut i: isize = 0;
        loop {
            if i == steps {
                break;
            }
            i += 1;

            let next: Game = self.get_next_board();
            match renderer {
                Renderer::Full => full_render(&next),
                Renderer::Dirty => dirty_render(self, &next),
                _ => panic!("Invalid renderer selected"),
            }
            *self = next;
            std::thread::sleep(std::time::Duration::from_millis(step_sleep));
        }
    }
}



pub fn full_render(board: &Game) {
    print!("\x1b[2J\x1b[H");
    for (it, cell) in board.cells.iter().enumerate() {
        if it % board.width == 0 && it != 0 {
            println!();
        }
        print!("{}", if *cell { LIVE_CHAR } else { DEAD_CHAR });
    }
}

pub fn dirty_render(prev: &Game, next: &Game) {
    let game_delta: Game = prev ^ next;
    for (it, delta) in game_delta.cells.iter().enumerate() {
        if *delta {
            let x: isize = (it % game_delta.width) as isize;
            let y: isize = (it / game_delta.width) as isize;
            print!("\x1b[{};{}H{}", y+1, x+1, if next[(x, y)] { LIVE_CHAR } else { DEAD_CHAR });
        }
    }
    std::io::stdout().flush().unwrap();
}
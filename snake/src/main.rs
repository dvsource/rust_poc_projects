use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode},
    execute, terminal,
};
use rand::Rng;
use std::{
    io::{stdout, Write, Result},
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

struct Snake {
    body: Vec<(u16, u16)>,
    direction: Direction,
}

struct Game {
    snake: Snake,
    food: (u16, u16),
    width: u16,
    height: u16,
    score: u32,
    game_over: bool,
}

impl Game {
    fn new(width: u16, height: u16) -> Self {
        Self {
            snake: Snake {
                body: vec![(width / 2, height / 2)],
                direction: Direction::Right,
            },
            food: (width / 4, height / 4),
            width,
            height,
            score: 0,
            game_over: false,
        }
    }

    fn update(&mut self) {
        // Handle input
        if event::poll(Duration::from_millis(1)).unwrap_or(false) {
            if let Event::Key(key_event) = event::read().unwrap() {
                match key_event.code {
                    KeyCode::Up if self.snake.direction != Direction::Down => {
                        self.snake.direction = Direction::Up
                    }
                    KeyCode::Down if self.snake.direction != Direction::Up => {
                        self.snake.direction = Direction::Down
                    }
                    KeyCode::Left if self.snake.direction != Direction::Right => {
                        self.snake.direction = Direction::Left
                    }
                    KeyCode::Right if self.snake.direction != Direction::Left => {
                        self.snake.direction = Direction::Right
                    }
                    KeyCode::Char('q') | KeyCode::Esc => self.game_over = true,
                    _ => {}
                }
            }
        }

        // Move snake
        let head = self.snake.body[0];
        let new_head = match self.snake.direction {
            Direction::Up => (head.0, head.1.wrapping_sub(1)),
            Direction::Down => (head.0, head.1.wrapping_add(1)),
            Direction::Left => (head.0.wrapping_sub(1), head.1),
            Direction::Right => (head.0.wrapping_add(1), head.1),
        };

        // Check collisions
        if new_head.0 >= self.width
            || new_head.1 >= self.height
            || self.snake.body.contains(&new_head)
        {
            self.game_over = true;
            return;
        }

        // Add new head
        self.snake.body.insert(0, new_head);

        // Check food
        if new_head == self.food {
            self.score += 1;
            // Generate new food that's not on snake
            loop {
                self.food = (
                    rand::thread_rng().gen_range(0..self.width),
                    rand::thread_rng().gen_range(0..self.height),
                );
                if !self.snake.body.contains(&self.food) {
                    break;
                }
            }
        } else {
            self.snake.body.pop();
        }
    }

    fn render(&self) -> Result<()> {
        let mut stdout = stdout();
        execute!(stdout, MoveTo(0, 0))?;

        // Draw top border
        print!("┌{}┐", "─".repeat(self.width as usize));
        println!("\r");

        // Draw game area
        for y in 0..self.height {
            print!("│");
            for x in 0..self.width {
                let pos = (x, y);
                if self.snake.body[0] == pos {
                    print!("●"); // Snake head
                } else if self.snake.body.contains(&pos) {
                    print!("○"); // Snake body
                } else if self.food == pos {
                    print!("★"); // Food
                } else {
                    print!(" ");
                }
            }
            println!("│\r");
        }

        // Draw bottom border and score
        print!("└{}┘", "─".repeat(self.width as usize));
        println!("\rScore: {}", self.score);
        println!("Use arrow keys to move, 'q' to quit\r");

        stdout.flush()?;
        Ok(())
    }
}

fn main() -> Result<()> {
    // Setup terminal
    execute!(stdout(), terminal::EnterAlternateScreen, Hide)?;
    terminal::enable_raw_mode()?;

    let mut game = Game::new(20, 20);
    let mut last_update = Instant::now();
    let frame_duration = Duration::from_millis(200);

    // Game loop
    while !game.game_over {
        game.update();
        game.render()?;

        // Sleep to maintain consistent speed
        let elapsed = last_update.elapsed();
        if elapsed < frame_duration {
            thread::sleep(frame_duration - elapsed);
        }
        last_update = Instant::now();
    }

    // Cleanup terminal
    execute!(stdout(), terminal::LeaveAlternateScreen, Show)?;
    terminal::disable_raw_mode()?;
    println!("Game Over! Final Score: {}", game.score);

    Ok(())
}
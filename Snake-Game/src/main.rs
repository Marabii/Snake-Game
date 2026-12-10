use std::collections::HashSet;
use std::hash::{BuildHasher, Hasher};
use std::time::Duration;
use std::{cmp, hash::RandomState, time::Instant};

use macroquad::prelude::*;

const COLUMN_COUNT: usize = 11;
const ROW_COUNT: usize = 8;
const GAME_TICK_IN_MS: u64 = 500;

fn window_conf() -> Conf {
    Conf {
        window_title: "Snake Game".to_owned(),
        window_width: 1280,
        window_height: 720,
        window_resizable: false,
        ..Default::default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    // (row, col)
    fn to_coords(&self) -> (isize, isize) {
        match self {
            Self::Up => (-1, 0),
            Self::Down => (1, 0),
            Self::Left => (0, -1),
            Self::Right => (0, 1),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    row: usize,
    col: usize,
}

impl Point {
    #[allow(unused)]
    fn new(row: usize, col: usize) -> Self {
        Self {
            row: row % ROW_COUNT,
            col: col % COLUMN_COUNT,
        }
    }

    fn from_signed(row: isize, col: isize) -> Self {
        Self {
            row: row.rem_euclid(ROW_COUNT as isize) as usize,
            col: col.rem_euclid(COLUMN_COUNT as isize) as usize,
        }
    }

    fn apply_dir(&mut self, dir: Direction) {
        let (d_row, d_col) = dir.to_coords();
        self.row = (self.row as isize + d_row).rem_euclid(ROW_COUNT as isize) as usize;
        self.col = (self.col as isize + d_col).rem_euclid(COLUMN_COUNT as isize) as usize;
    }
}

struct Snake {
    body: Vec<Point>,
    old_positions: Vec<Point>,
    new_frame_time: Instant, // When a single snake body part should arrive at its correct place.
    old_time_frame: Instant,
}

impl Snake {
    fn new() -> Self {
        let mut body = Vec::new();
        let snake_head =
            Point::from_signed((ROW_COUNT / 2 + 1) as isize, (COLUMN_COUNT / 2) as isize);
        let snake_tail = Point::from_signed((ROW_COUNT / 2) as isize, (COLUMN_COUNT / 2) as isize);

        body.push(snake_head);
        body.push(snake_tail);

        let old_positions = body.clone();

        Self {
            body,
            new_frame_time: Instant::now(),
            old_positions,
            old_time_frame: Instant::now(),
        }
    }

    fn render_snake(&self, row_h: f32, col_w: f32) {
        let curr_time = Instant::now();
        let t = (curr_time - self.old_time_frame).as_millis() as f32 / GAME_TICK_IN_MS as f32;

        if self.body.len() > self.old_positions.len() {
            let tail = self.body.first().unwrap();

            draw_rectangle(
                tail.col as f32 * col_w,
                tail.row as f32 * row_h,
                col_w,
                row_h,
                LIME,
            );
        }

        for i in 0..self.old_positions.len() {
            let a = &self.old_positions[i];
            let b = &self.body[i + self.body.len() - self.old_positions.len()];

            let d_a_b_col = b.col as f32 - a.col as f32;
            let d_a_b_row = b.row as f32 - a.row as f32;

            if d_a_b_col.abs() < COLUMN_COUNT as f32 - 1.0
                && d_a_b_row.abs() < ROW_COUNT as f32 - 1.0
            {
                draw_rectangle(
                    (a.col as f32 + t * d_a_b_col) * col_w,
                    (a.row as f32 + t * d_a_b_row) * row_h,
                    col_w,
                    row_h,
                    LIME,
                );
            } else if d_a_b_col.abs() >= COLUMN_COUNT as f32 - 1.0
                && d_a_b_row.abs() < ROW_COUNT as f32 - 1.0
            {
                if b.col > a.col {
                    draw_rectangle(
                        -col_w * t,
                        (a.row as f32 + t * d_a_b_row) * row_h,
                        col_w,
                        row_h,
                        LIME,
                    );

                    draw_rectangle(
                        b.col as f32 * col_w + (1.0 - t) * col_w,
                        (a.row as f32 + t * d_a_b_row) * row_h,
                        col_w,
                        row_h,
                        LIME,
                    );
                } else {
                    draw_rectangle(
                        a.col as f32 * col_w + t * col_w,
                        (a.row as f32 + t * d_a_b_row) * row_h,
                        col_w,
                        row_h,
                        LIME,
                    );

                    draw_rectangle(
                        b.col as f32 * col_w - (1.0 - t) * col_w,
                        (a.row as f32 + t * d_a_b_row) * row_h,
                        col_w,
                        row_h,
                        LIME,
                    );
                }
            } else {
                if b.row > a.row {
                    draw_rectangle(
                        (a.col as f32 + t * d_a_b_col) * col_w,
                        -row_h * t,
                        col_w,
                        row_h,
                        LIME,
                    );

                    draw_rectangle(
                        (a.col as f32 + t * d_a_b_col) * col_w,
                        b.row as f32 * row_h + (1.0 - t) * row_h,
                        col_w,
                        row_h,
                        LIME,
                    );
                } else {
                    draw_rectangle(
                        (a.col as f32 + t * d_a_b_col) * col_w,
                        a.row as f32 * row_h + t * row_h,
                        col_w,
                        row_h,
                        LIME,
                    );

                    draw_rectangle(
                        (a.col as f32 + t * d_a_b_col) * col_w,
                        b.row as f32 * row_h - (1.0 - t) * row_h,
                        col_w,
                        row_h,
                        LIME,
                    );
                }
            }
        }
    }

    // Returns Vec<Point> the positions where the snake should be at the next tick.
    fn advance(&self, dir: Direction) -> Vec<Point> {
        let mut next_positions: Vec<Point> = Vec::with_capacity(self.body.len());
        next_positions.extend_from_slice(&self.body[1..self.body.len()]);

        let mut head = self.body.last().cloned().unwrap();
        head.apply_dir(dir);
        next_positions.push(head);
        next_positions
    }

    fn grow(&self, dir: Direction) -> Vec<Point> {
        let mut next_positions: Vec<Point> = Vec::with_capacity(self.body.len() + 1);
        next_positions.extend_from_slice(&self.body[0..self.body.len()]);

        let mut head = self.body.last().cloned().unwrap();
        head.apply_dir(dir);
        next_positions.push(head);
        next_positions
    }

    fn change_positions(&mut self, new_positions: Vec<Point>) {
        self.old_time_frame = Instant::now();
        self.new_frame_time = Instant::now() + Duration::from_millis(GAME_TICK_IN_MS);
        let old_positions = std::mem::take(&mut self.body);
        self.old_positions = old_positions;
        self.body = new_positions;
    }

    fn bit_itself(&self, new_head_pos: &Point) -> bool {
        self.body.contains(new_head_pos)
    }

    fn get_score(&self) -> usize {
        self.body.len()
    }
}

struct Apples {
    apples: HashSet<Point>,
    apple_texture: Texture2D,
}

impl Apples {
    fn new(apple_texture: Texture2D) -> Self {
        Self {
            apples: HashSet::new(),
            apple_texture,
        }
    }

    fn render_apples(&self, row_h: f32, col_w: f32) {
        for apple in &self.apples {
            draw_texture_ex(
                &self.apple_texture,
                apple.col as f32 * col_w,
                apple.row as f32 * row_h,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(col_w, row_h)),
                    ..Default::default()
                },
            );
        }
    }

    fn add_apples(&mut self, snake: &Snake) {
        if self.apples.is_empty() {
            let mut empty_slots = Vec::new();

            for row in 0..ROW_COUNT {
                for col in 0..COLUMN_COUNT {
                    let p = Point::new(row, col);
                    if !snake.body.contains(&p) {
                        empty_slots.push(p);
                    }
                }
            }

            let remaining_apples = rand::gen_range(1, cmp::min(4, empty_slots.len() + 1));

            for _ in 0..remaining_apples {
                let apple_slot_idx = rand::gen_range(0, empty_slots.len());
                let apple_slot = empty_slots[apple_slot_idx];
                self.apples.insert(apple_slot);
                empty_slots.remove(apple_slot_idx);
            }
        }
    }

    fn is_there_an_apple(&self, p: &Point) -> bool {
        self.apples.contains(p)
    }

    fn eat_apple(&mut self, p: &Point) {
        let was_eaten = self.apples.remove(p);
        if !was_eaten {
            panic!("Tried eating an apple that doesn't exist");
        }
    }
}

struct SnakeGame {
    snake: Snake,
    apples: Apples,

    direction: Direction,

    #[allow(unused)]
    screen_width: f32,

    #[allow(unused)]
    screen_height: f32,

    col_w: f32,
    row_h: f32,

    is_game_over: bool,
}

impl SnakeGame {
    fn new(screen_width: f32, screen_height: f32, apple_texture: Texture2D) -> Self {
        let col_w = screen_width / COLUMN_COUNT as f32;
        let row_h = screen_height / ROW_COUNT as f32;

        let default_direction = Direction::Up;

        Self {
            snake: Snake::new(),
            apples: Apples::new(apple_texture),
            col_w,
            row_h,
            screen_width,
            screen_height,
            direction: default_direction,
            is_game_over: false,
        }
    }

    fn render_frame(&self) {
        self.apples.render_apples(self.row_h, self.col_w);
        self.snake.render_snake(self.row_h, self.col_w);
        self.render_score();
    }

    fn render_game_over(&self) {
        draw_text(
            format!("Game Over! Your score is: {}", self.snake.get_score()),
            20.0,
            40.0,
            30.0,
            WHITE,
        );
    }

    fn update_state(&mut self) {
        let dir = self.direction;
        let mut new_positions = self.snake.advance(dir);

        if self.apples.is_there_an_apple(new_positions.last().unwrap()) {
            self.apples.eat_apple(new_positions.last().unwrap());
            let grown_snake = self.snake.grow(dir);
            new_positions = grown_snake;
        }

        if self.snake.bit_itself(new_positions.last().unwrap()) {
            self.is_game_over = true;
            return;
        }

        self.snake.change_positions(new_positions);
        self.apples.add_apples(&self.snake);
    }

    fn render_score(&self) {
        draw_text(
            format!("Your score is: {}", self.snake.get_score()),
            10.0,
            self.screen_height - 20.0,
            20.0,
            WHITE,
        );
    }

    fn update_direction(&mut self, d: Direction) {
        self.direction = d;
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    set_pc_assets_folder("assets");
    let apple_texture = load_texture("apple.png").await.unwrap();

    let mut game = SnakeGame::new(screen_width(), screen_height(), apple_texture);

    let mut instant = Instant::now();

    let seed: u64 = RandomState::new().build_hasher().finish();
    rand::srand(seed);

    loop {
        clear_background(DARKGRAY);
        if !game.is_game_over {
            game.render_frame();

            let duration = instant.elapsed();

            if duration.as_millis() > GAME_TICK_IN_MS as u128 {
                instant = Instant::now();
                game.update_state();
            }

            let current = game.direction; // the direction the snake actually last moved in

            if is_key_down(KeyCode::Right) && current != Direction::Left {
                game.update_direction(Direction::Right);
            }
            if is_key_down(KeyCode::Down) && current != Direction::Up {
                game.update_direction(Direction::Down);
            }
            if is_key_down(KeyCode::Left) && current != Direction::Right {
                game.update_direction(Direction::Left);
            }
            if is_key_down(KeyCode::Up) && current != Direction::Down {
                game.update_direction(Direction::Up);
            }
        } else {
            game.render_game_over();
        }

        next_frame().await;

        // thread::sleep(Duration::from_millis(300));
    }
}

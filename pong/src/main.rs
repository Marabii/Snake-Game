use macroquad::prelude::*;

const SCORE_FONT_SIZE: f32 = 100.0;

const GAME_TICK_IN_S: f32 = 1.0 / 120.0;

const WINDOW_WIDTH_IN_PX: f32 = 1280.0;
const WINDOW_HEIGHT_IN_PX: f32 = 720.0;

const BATON_WIDTH_IN_PX: f32 = 10.0;
const BATON_HEIGHT_IN_PX: f32 = 100.0;
const BATON_EDGE_PADDING_IN_PX: f32 = 10.0;

const BALL_SIDE_LEN_IN_PX: f32 = 20.0;

fn window_conf() -> Conf {
    Conf {
        window_title: "Pong Game".to_owned(),
        window_width: WINDOW_WIDTH_IN_PX as i32,
        window_height: WINDOW_HEIGHT_IN_PX as i32,
        window_resizable: false,
        ..Default::default()
    }
}

// Helper
fn draw_dashed_line(
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    dash_length: f32,
    gap_length: f32,
    thickness: f32,
    color: Color,
) {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let total_length = dx.hypot(dy);
    if total_length == 0.0 {
        return;
    }

    let dir_x = dx / total_length;
    let dir_y = dy / total_length;
    let step = dash_length + gap_length;
    let mut dist = 0.0;

    while dist < total_length {
        let end_dist = (dist + dash_length).min(total_length);
        draw_line(
            x1 + dir_x * dist,
            y1 + dir_y * dist,
            x1 + dir_x * end_dist,
            y1 + dir_y * end_dist,
            thickness,
            color,
        );
        dist += step;
    }
}

struct Baton {
    rec: Rect,
    speed: f32,
    prev_dir: f32, // +1 if going down, -1 if up, 0 if it wasn't moving.
}

impl Baton {
    fn new(center: Vec2) -> Self {
        Self {
            rec: Rect::new(
                center.x - BATON_WIDTH_IN_PX / 2.0,
                center.y - BATON_HEIGHT_IN_PX / 2.0,
                BATON_WIDTH_IN_PX,
                BATON_HEIGHT_IN_PX,
            ),
            speed: 600.0,
            prev_dir: 0.0,
        }
    }

    fn render_baton(&self) {
        draw_rectangle(
            self.rec.x,
            self.rec.y,
            BATON_WIDTH_IN_PX,
            BATON_HEIGHT_IN_PX,
            WHITE,
        );
    }

    fn move_up(&mut self) {
        let mut y = self.rec.y - self.speed * GAME_TICK_IN_S;
        if y <= 0.0 {
            y = 0.0;
        }

        self.rec.y = y;
        self.prev_dir = -1.0;
    }

    fn move_down(&mut self) {
        let mut y = self.rec.y + self.speed * GAME_TICK_IN_S;
        if y >= WINDOW_HEIGHT_IN_PX - BATON_HEIGHT_IN_PX {
            y = WINDOW_HEIGHT_IN_PX - BATON_HEIGHT_IN_PX;
        }

        self.rec.y = y;
        self.prev_dir = 1.0;
    }
}

struct Ball {
    rec: Rect,
    ball_direction: Vec2,
    speed: f32, // Number of pixels traversed in a single tick.
}

impl Ball {
    fn new(side: Side) -> Self {
        let x = match side {
            Side::Player1 => -1.0,
            Side::Player2 => 1.0,
        };

        Self {
            rec: Rect::new(
                WINDOW_WIDTH_IN_PX / 2.0 - BALL_SIDE_LEN_IN_PX / 2.0,
                WINDOW_HEIGHT_IN_PX / 2.0 - BALL_SIDE_LEN_IN_PX / 2.0,
                BALL_SIDE_LEN_IN_PX,
                BALL_SIDE_LEN_IN_PX,
            ),
            ball_direction: Vec2::new(x, 0.0),
            speed: 1500.0,
        }
    }

    // returns (did player 1 lose, did player 2 lose, new_pos)
    fn calculate_ball_state(&mut self, b1: &Baton, b2: &Baton) -> (bool, bool, Rect) {
        let mut new_pos = self
            .rec
            .offset(self.ball_direction * self.speed * GAME_TICK_IN_S);

        if new_pos.top() < 0.0 {
            self.ball_direction.y = -self.ball_direction.y;
            new_pos.y = 0.0;
        }

        if new_pos.bottom() > WINDOW_HEIGHT_IN_PX {
            self.ball_direction.y = -self.ball_direction.y;
            new_pos.y = WINDOW_HEIGHT_IN_PX - self.rec.h;
        }

        if new_pos.overlaps(&b1.rec) {
            self.ball_direction.x = -self.ball_direction.x;
            new_pos.x = b1.rec.right();
            self.add_y_speed(b1);
        }

        if new_pos.overlaps(&b2.rec) {
            self.ball_direction.x = -self.ball_direction.x;
            new_pos.x = b2.rec.left() - BALL_SIDE_LEN_IN_PX;
            self.add_y_speed(b2);
        }

        if new_pos.left() <= 0.0 {
            return (true, false, new_pos);
        }

        if new_pos.right() >= WINDOW_WIDTH_IN_PX {
            return (false, true, new_pos);
        }

        (false, false, new_pos)
    }

    fn add_y_speed(&mut self, b: &Baton) {
        let mut ball_dir = self.ball_direction.y + 0.10 * b.prev_dir;
        if ball_dir > 1.0 {
            ball_dir = 1.0;
        }

        if ball_dir < -1.0 {
            ball_dir = -1.0;
        }

        self.ball_direction.y = ball_dir;
    }

    fn update_ball_state(&mut self, new_pos: Rect) {
        self.rec = new_pos;
    }

    fn render_ball(&self) {
        draw_rectangle(
            self.rec.x,
            self.rec.y,
            BALL_SIDE_LEN_IN_PX as f32,
            BALL_SIDE_LEN_IN_PX as f32,
            WHITE,
        );
    }
}

enum Side {
    Player1,
    Player2,
}

struct Player {
    baton: Baton,
    score: u32,
    side: Side,
}

impl Player {
    fn new(side: Side) -> Self {
        let center = match side {
            Side::Player1 => Vec2::new(
                BATON_EDGE_PADDING_IN_PX as f32,
                WINDOW_HEIGHT_IN_PX as f32 / 2.0,
            ),

            Side::Player2 => Vec2::new(
                WINDOW_WIDTH_IN_PX as f32 - BATON_EDGE_PADDING_IN_PX as f32,
                WINDOW_HEIGHT_IN_PX as f32 / 2.0,
            ),
        };

        let baton = Baton::new(center);

        Self {
            baton,
            score: 0,
            side,
        }
    }

    fn render_player(&self) {
        self.baton.render_baton();

        let score_x = match self.side {
            Side::Player1 => WINDOW_WIDTH_IN_PX / 2.0 - 100.0 - (SCORE_FONT_SIZE / 2.0) as f32,
            Side::Player2 => WINDOW_WIDTH_IN_PX / 2.0 + 100.0,
        };

        let score_y = WINDOW_HEIGHT_IN_PX / 2.0 - 300.0;

        draw_text(
            format!("{}", self.score),
            score_x as f32,
            score_y as f32,
            SCORE_FONT_SIZE,
            WHITE,
        );
    }
}

struct PongGame {
    player1: Player,
    player2: Player,
    ball: Ball,
}

impl PongGame {
    fn new() -> Self {
        Self {
            player1: Player::new(Side::Player1),
            player2: Player::new(Side::Player2),
            ball: Ball::new(Side::Player1),
        }
    }

    fn render_frame(&self) {
        // draw vertical separator
        draw_dashed_line(
            WINDOW_WIDTH_IN_PX as f32 / 2.0,
            0.0,
            WINDOW_WIDTH_IN_PX as f32 / 2.0,
            WINDOW_HEIGHT_IN_PX as f32,
            40.0,
            30.0,
            5.0,
            GRAY,
        );

        self.player1.render_player();
        self.player2.render_player();
        self.ball.render_ball();
    }

    fn update_state(&mut self) {
        let (did_p1_lose, did_p2_lose, new_pos) = self
            .ball
            .calculate_ball_state(&self.player1.baton, &self.player2.baton);

        if did_p1_lose {
            self.player2.score += 1;
            self.restart_game(Side::Player2);
            return;
        }

        if did_p2_lose {
            self.player1.score += 1;
            self.restart_game(Side::Player1);
            return;
        }

        self.ball.update_ball_state(new_pos);
        self.player1.baton.prev_dir = 0.0;
        self.player2.baton.prev_dir = 0.0;
    }

    fn restart_game(&mut self, side: Side) {
        self.ball = Ball::new(side)
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut pong_game = PongGame::new();
    let mut accumulator: f32 = 0.0;

    loop {
        clear_background(DARKGRAY);

        while accumulator >= GAME_TICK_IN_S {
            pong_game.update_state();
            accumulator -= GAME_TICK_IN_S;
        }

        pong_game.render_frame();

        accumulator += get_frame_time();

        // w,s for player 1
        if is_key_down(KeyCode::W) {
            pong_game.player1.baton.move_up();
        }

        if is_key_down(KeyCode::S) {
            pong_game.player1.baton.move_down();
        }

        // arrow keys for player 2
        if is_key_down(KeyCode::Up) {
            pong_game.player2.baton.move_up();
        }

        if is_key_down(KeyCode::Down) {
            pong_game.player2.baton.move_down();
        }

        next_frame().await;
    }
}

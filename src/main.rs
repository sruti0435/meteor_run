use bracket_lib::prelude::*;

const WIDTH: i32 = 64;
const HEIGHT: i32 = 36;
const SHIP_Y: i32 = HEIGHT - 4;

struct Meteor {
    x: i32,
    y: f32,
}

enum Screen {
    Ready,
    Playing,
    Crashed,
}

struct Game {
    screen: Screen,
    ship_x: f32,
    meteors: Vec<Meteor>,
    until_spawn: f32,
    score: u32,
    best: u32,
    rng: RandomNumberGenerator,
}

impl Game {
    fn new() -> Self {
        Self {
            screen: Screen::Ready,
            ship_x: WIDTH as f32 / 2.0,
            meteors: Vec::new(),
            until_spawn: 0.0,
            score: 0,
            best: 0,
            rng: RandomNumberGenerator::new(),
        }
    }

    fn start(&mut self) {
        self.screen = Screen::Playing;
        self.ship_x = WIDTH as f32 / 2.0;
        self.meteors.clear();
        self.until_spawn = 0.0;
        self.score = 0;
    }

    fn update(&mut self, dt: f32, direction: f32) {
        self.ship_x = (self.ship_x + direction * 34.0 * dt).clamp(2.0, (WIDTH - 3) as f32);
        self.until_spawn -= dt;
        if self.until_spawn <= 0.0 {
            self.meteors.push(Meteor {
                x: self.rng.range(2, WIDTH - 2),
                y: 3.0,
            });
            self.until_spawn += (0.72 - self.score as f32 * 0.012).max(0.20);
        }

        let speed = (13.0 + self.score as f32 * 0.35).min(32.0);
        let ship_x = self.ship_x.round() as i32;
        for meteor in &mut self.meteors {
            let previous = meteor.y.floor() as i32;
            meteor.y += speed * dt;
            let current = meteor.y.floor() as i32;
            if (meteor.x - ship_x).abs() <= 2 && previous <= SHIP_Y && current >= SHIP_Y {
                self.screen = Screen::Crashed;
                return;
            }
        }

        let before = self.meteors.len();
        self.meteors.retain(|meteor| meteor.y < (HEIGHT - 1) as f32);
        self.score += (before - self.meteors.len()) as u32;
        self.best = self.best.max(self.score);
    }

    fn draw(&self, ctx: &mut BTerm) {
        let sky = RGB::from_u8(13, 19, 40);
        let muted = RGB::from_u8(126, 155, 190);
        let cyan = RGB::from_u8(107, 234, 231);
        let amber = RGB::from_u8(255, 177, 99);
        ctx.cls_bg(sky);

        for star in 0..94 {
            let x = 1 + (star * 17 + star / 4) % (WIDTH - 2);
            let y = 3 + (star * 11 + star / 7) % (HEIGHT - 4);
            ctx.set(x, y, RGB::from_u8(41, 57, 87), sky, to_cp437('.'));
        }
        ctx.draw_hollow_box(0, 2, WIDTH - 1, HEIGHT - 3, muted, sky);
        ctx.print_color(1, 1, cyan, sky, "METEOR RUN");
        ctx.print_color(
            WIDTH - 27,
            1,
            muted,
            sky,
            format!("DODGED {:>4}    BEST {:>4}", self.score, self.best),
        );

        for meteor in &self.meteors {
            let y = meteor.y.floor() as i32;
            if y > 3 {
                ctx.set(meteor.x, y - 1, muted, sky, to_cp437('|'));
            }
            ctx.print_color(meteor.x - 1, y, amber, sky, "[*]");
        }
        ctx.print_color(self.ship_x.round() as i32 - 1, SHIP_Y, cyan, sky, "<^>");

        let (title, action) = match self.screen {
            Screen::Playing => return,
            Screen::Ready => ("DODGE THE METEORS", "Press SPACE to launch"),
            Screen::Crashed => ("SHIP LOST", "Press SPACE to retry"),
        };
        let panel = RGB::from_u8(25, 35, 63);
        for y in 12..20 {
            for x in 10..54 {
                ctx.set(x, y, cyan, panel, to_cp437(' '));
            }
        }
        ctx.draw_hollow_box(10, 12, 43, 7, muted, panel);
        ctx.print_color_centered(14, cyan, panel, title);
        ctx.print_color_centered(16, amber, panel, action);
        ctx.print_color_centered(18, muted, panel, "Arrows / A D to steer   |   ESC to quit");
    }
}

impl GameState for Game {
    fn tick(&mut self, ctx: &mut BTerm) {
        if ctx.key == Some(VirtualKeyCode::Escape) {
            ctx.quitting = true;
            return;
        }

        match self.screen {
            Screen::Playing => {
                let input = INPUT.lock();
                let left = input.is_key_pressed(VirtualKeyCode::Left)
                    || input.is_key_pressed(VirtualKeyCode::A);
                let right = input.is_key_pressed(VirtualKeyCode::Right)
                    || input.is_key_pressed(VirtualKeyCode::D);
                let direction = i32::from(right) - i32::from(left);
                self.update(
                    (ctx.frame_time_ms / 1000.0).clamp(0.0, 0.05),
                    direction as f32,
                );
            }
            _ if ctx.key == Some(VirtualKeyCode::Space) => self.start(),
            _ => {}
        }

        self.draw(ctx);
    }
}

fn open_window() -> BResult<BTerm> {
    let builder = BTermBuilder::simple(WIDTH, HEIGHT)?
        // The Wayland title renderer in winit 0.27 crashes on the space glyph.
        .with_title("Meteor-Run")
        .with_tile_dimensions(12, 16)
        .with_fps_cap(60.0);

    // Winit 0.27 panics when neither desktop backend can connect.
    let display_failure = |payload: &dyn std::any::Any| {
        payload.downcast_ref::<String>().is_some_and(|message| {
            message.starts_with("Failed to initialize any backend!")
                || message.starts_with("Failed to initialize Wayland backend:")
                || message.starts_with("Failed to initialize X11 backend:")
        })
    };
    let previous_hook = std::sync::Arc::new(std::panic::take_hook());
    let startup_hook = previous_hook.clone();
    std::panic::set_hook(Box::new(move |info| {
        if !display_failure(info.payload()) {
            startup_hook(info);
        }
    }));

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| builder.build()));
    std::panic::set_hook(Box::new(move |info| previous_hook(info)));

    match result {
        Ok(result) => result,
        Err(payload) => match payload.downcast_ref::<String>() {
            Some(message) if display_failure(payload.as_ref()) => Err(format!(
                "Meteor Run could not connect to Wayland or X11. Run cargo run from a terminal in your desktop session. Window backend reported: {message}"
            )
            .into()),
            _ => std::panic::resume_unwind(payload),
        },
    }
}

fn main() -> BError {
    let ctx = open_window()?;
    main_loop(ctx, Game::new())
}

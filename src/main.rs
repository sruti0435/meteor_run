use bracket_lib::prelude::*;

const WIDTH: i32 = 64;
const HEIGHT: i32 = 36;
const SHIP_Y: i32 = HEIGHT - 4;
const TILE_WIDTH: i32 = 12;
const TILE_HEIGHT: i32 = 16;
const SPRITE_SIZE: i32 = 3 * TILE_WIDTH;
const SHIP_LAYER: usize = 1;
const BROWN_METEOR_LAYER: usize = 2;
const GREY_METEOR_LAYER: usize = 3;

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
        let sky = RGB::from_u8(8, 13, 27);
        let panel = RGB::from_u8(21, 31, 52);
        let border = RGB::from_u8(57, 79, 110);
        let muted = RGB::from_u8(150, 170, 198);
        let white = RGB::from_u8(237, 245, 255);
        let cyan = RGB::from_u8(103, 244, 216);
        let amber = RGB::from_u8(255, 163, 106);
        ctx.cls_bg(sky);

        for star in 0..94 {
            let x = 1 + (star * 17 + star / 4) % (WIDTH - 2);
            let y = 3 + (star * 11 + star / 7) % (HEIGHT - 4);
            let (glyph, color) = if star % 11 == 0 {
                ('+', border)
            } else {
                ('.', RGB::from_u8(36, 50, 75))
            };
            ctx.set(x, y, color, sky, to_cp437(glyph));
        }
        ctx.draw_hollow_box(0, 2, WIDTH - 1, HEIGHT - 3, border, sky);
        ctx.print_color(2, 1, sky, cyan, " METEOR RUN ");
        ctx.print_color(29, 0, muted, sky, "DODGED");
        ctx.print_color(29, 1, white, sky, format!("{:04}", self.score));
        ctx.print_color(43, 0, muted, sky, "BEST");
        ctx.print_color(43, 1, cyan, sky, format!("{:04}", self.best));
        ctx.print_color(52, 1, muted, panel, " ESC QUIT ");

        if matches!(self.screen, Screen::Playing) {
            for meteor in &self.meteors {
                let y = meteor.y as i32;
                if y > 3 {
                    ctx.set(meteor.x, y - 1, border, sky, to_cp437(':'));
                }
            }
        }
        let ship_x = self.ship_x.round() as i32;
        ctx.set(ship_x, SHIP_Y + 1, border, sky, to_cp437(':'));

        self.draw_sprites(ctx);

        let (title, detail, action, accent) = match self.screen {
            Screen::Playing => return,
            Screen::Ready => (
                "DODGE THE METEORS",
                "Use Left / Right or A / D to steer.".to_string(),
                "  SPACE  /  LAUNCH  ",
                cyan,
            ),
            Screen::Crashed => (
                "SHIP LOST",
                format!("Dodged: {}    Best: {}", self.score, self.best),
                "  SPACE  /  RETRY  ",
                amber,
            ),
        };
        ctx.draw_box(9, 11, 45, 12, border, panel);
        ctx.print_color_centered(15, white, panel, title);
        ctx.print_color_centered(17, muted, panel, detail);
        ctx.print_color_centered(20, sky, accent, action);
    }

    fn draw_sprites(&self, ctx: &mut BTerm) {
        let white = RGBA::from_u8(255, 255, 255, 255);
        let ship_tint = if matches!(self.screen, Screen::Crashed) {
            RGBA::from_u8(255, 150, 110, 255)
        } else {
            white
        };
        ctx.set_active_console(SHIP_LAYER);
        ctx.cls();
        ctx.add_sprite(
            sprite_rect(self.ship_x.round() as i32, SHIP_Y),
            0,
            ship_tint,
            0,
        );
        if !matches!(self.screen, Screen::Playing) {
            ctx.add_sprite(sprite_rect(WIDTH / 2, 13), 0, ship_tint, 0);
        }

        for layer in [BROWN_METEOR_LAYER, GREY_METEOR_LAYER] {
            ctx.set_active_console(layer);
            ctx.cls();
        }
        if matches!(self.screen, Screen::Playing) {
            for meteor in &self.meteors {
                let layer = if meteor.x % 2 == 0 {
                    BROWN_METEOR_LAYER
                } else {
                    GREY_METEOR_LAYER
                };
                ctx.set_active_console(layer);
                ctx.add_sprite(sprite_rect(meteor.x, meteor.y as i32), 0, white, 0);
            }
        }
        ctx.set_active_console(0);
    }
}

fn sprite_rect(x: i32, y: i32) -> Rect {
    let center_y = y * TILE_HEIGHT + TILE_HEIGHT / 2;
    let top = (center_y - SPRITE_SIZE / 2)
        .clamp(3 * TILE_HEIGHT, (HEIGHT - 1) * TILE_HEIGHT - SPRITE_SIZE);
    Rect::with_size((x - 1) * TILE_WIDTH, top, SPRITE_SIZE, SPRITE_SIZE)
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
    let mut builder = BTermBuilder::simple(WIDTH, HEIGHT)?
        // The Wayland title renderer in winit 0.27 crashes on the space glyph.
        .with_title("Meteor-Run")
        .with_tile_dimensions(TILE_WIDTH, TILE_HEIGHT)
        .with_fps_cap(60.0);

    // The sprite layers use pixels while the text console uses cells.
    let images: [(&str, &[u8], i32); 3] = [
        ("ship.png", include_bytes!("../assets/ship.png"), 222),
        ("meteor.png", include_bytes!("../assets/meteor.png"), 43),
        (
            "meteor-grey.png",
            include_bytes!("../assets/meteor-grey.png"),
            43,
        ),
    ];
    for (sheet_index, (name, png, size)) in images.into_iter().enumerate() {
        EMBED.lock().add_resource(name.to_string(), png);
        builder = builder
            .with_sprite_sheet(SpriteSheet::new(name).add_sprite(Rect::with_size(0, 0, size, size)))
            .with_sprite_console(WIDTH * TILE_WIDTH, HEIGHT * TILE_HEIGHT, sheet_index);
    }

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

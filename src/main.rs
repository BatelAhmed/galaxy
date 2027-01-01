use macroquad::prelude::*;
use macroquad::rand::gen_range;

const STARS: usize = 10000;
const SIZE: f32 = 330.0;
const PULL: f32 = 1000000.0;

struct Star {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    color: Color,
}

/// makes all the stars in a spiral shape
/// returns a list of stars
fn make_stars() -> Vec<Star> {
    let mut stars = Vec::new();
    for i in 0..STARS {
        let dist = gen_range(15.0, SIZE);
        let mut angle = dist * 0.012 + gen_range(-0.6, 0.6);

        // every other star goes on the opposite side, so there's 2 arms
        if i % 2 == 0 {
            angle += 3.14;
        }

        // how fast it needs to go to stay in a circle
        // the random part makes it look less perfect
        let speed = f32::sqrt(PULL / dist) * gen_range(0.9, 1.1);

        // fades from orange in the middle to blue on the outside
        let t = dist / SIZE;
        let color = Color::new(1.0 - 0.6 * t, 0.75 - 0.1 * t, 0.45 + 0.55 * t, 0.8);

        stars.push(Star {
            x: angle.cos() * dist,
            y: angle.sin() * dist,
            vx: -angle.sin() * speed,
            vy: angle.cos() * speed,
            color: color,
        });
    }
    stars
}

/// pulls each star toward every black hole, then moves it
/// returns nothing, just changes the stars
fn move_stars(stars: &mut Vec<Star>, holes: &Vec<(f32, f32)>, dt: f32) {
    for star in stars {
        for hole in holes {
            let dx = hole.0 - star.x;
            let dy = hole.1 - star.y;
            let mut dist = f32::sqrt(dx * dx + dy * dy);
            // so we don't divide by something tiny
            if dist < 5.0 {
                dist = 5.0;
            }

            let pull = PULL / (dist * dist);
            star.vx += dx / dist * pull * dt;
            star.vy += dy / dist * pull * dt;
        }

        star.x += star.vx * dt;
        star.y += star.vy * dt;
    }
}

/// window settings, high_dpi makes it sharp on a mac
/// returns the settings
fn window() -> Conf {
    Conf {
        window_title: "galaxy".to_string(),
        window_width: 1000,
        window_height: 800,
        high_dpi: true,
        ..Default::default()
    }
}

/// opens the window and keeps drawing the stars
#[macroquad::main(window)]
async fn main() {
    let mut stars = make_stars();
    // the first one is the middle of the galaxy
    let mut holes = vec![(0.0, 0.0)];
    let mut paused = false;
    let mut zoom = 1.0;

    loop {
        let mid_x = screen_width() / 2.0;
        let mid_y = screen_height() / 2.0;

        // space to pause
        if is_key_pressed(KeyCode::Space) {
            paused = !paused;
        }

        // scroll to zoom, but not too far in or out
        let scroll = mouse_wheel().1;
        if scroll > 0.0 {
            zoom *= 1.05;
        }
        if scroll < 0.0 {
            zoom /= 1.05;
        }
        zoom = clamp(zoom, 0.2, 5.0);

        // click to add a black hole
        // divide by zoom so it goes where the mouse is
        if is_mouse_button_pressed(MouseButton::Left) {
            let (x, y) = mouse_position();
            holes.push(((x - mid_x) / zoom, (y - mid_y) / zoom));
        }

        // r starts over
        if is_key_pressed(KeyCode::R) {
            stars = make_stars();
            holes = vec![(0.0, 0.0)];
            zoom = 1.0;
            paused = false;
        }

        // time since the last frame, capped so lag doesn't mess it up
        let dt = get_frame_time().min(0.03);
        if !paused {
            move_stars(&mut stars, &holes, dt);
        }

        clear_background(BLACK);
        for star in &stars {
            let x = mid_x + star.x * zoom;
            let y = mid_y + star.y * zoom;
            draw_rectangle(x, y, 1.5, 1.5, star.color);
        }
        for hole in &holes {
            let x = mid_x + hole.0 * zoom;
            let y = mid_y + hole.1 * zoom;
            draw_circle_lines(x, y, 6.0, 2.0, WHITE);
        }
        draw_text("click: black hole   scroll: zoom   space: pause   r: restart", 10.0, 20.0, 20.0, WHITE);

        next_frame().await;
    }
}
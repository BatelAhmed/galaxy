use macroquad::prelude::*;
use macroquad::rand::gen_range;

const STARS: usize = 5000;
const PULL: f32 = 500000.0;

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
        let dist = gen_range(15.0, 250.0);
        let mut angle = dist * 0.015 + gen_range(-0.6, 0.6);

        // every other star goes on the opposite side, so there's 2 arms
        if i % 2 == 0 {
            angle += 3.14;
        }

        // how fast it needs to go to stay in a circle
        let speed = f32::sqrt(PULL / dist);

        // orange if it's close, blue if it's far
        let color = if dist < 100.0 { ORANGE } else { SKYBLUE };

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

/// pulls each star to the middle, then moves it
/// returns nothing, just changes the stars
fn move_stars(stars: &mut Vec<Star>, dt: f32) {
    for star in stars {
        let mut dist = f32::sqrt(star.x * star.x + star.y * star.y);
        // so we don't divide by something tiny
        if dist < 5.0 {
            dist = 5.0;
        }

        let pull = PULL / (dist * dist);
        star.vx -= star.x / dist * pull * dt;
        star.vy -= star.y / dist * pull * dt;

        star.x += star.vx * dt;
        star.y += star.vy * dt;
    }
}

/// opens the window and keeps drawing the stars
#[macroquad::main("galaxy")]
async fn main() {
    let mut stars = make_stars();

    loop {
        // time since the last frame, capped so lag doesn't mess it up
        let dt = get_frame_time().min(0.03);
        move_stars(&mut stars, dt);

        clear_background(BLACK);
        for star in &stars {
            let x = screen_width() / 2.0 + star.x;
            let y = screen_height() / 2.0 + star.y;
            draw_circle(x, y, 1.0, star.color);
        }

        next_frame().await;
    }
}
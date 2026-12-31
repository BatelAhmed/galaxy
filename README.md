# galaxy

A little spiral galaxy made in Rust. 10,000 stars orbit the middle, and the arms twist up as it spins. Click anywhere to drop a black hole and wreck it.

https://github.com/user-attachments/assets/d3bdb123-b9e2-4769-b89c-5b4c7eb82df5


## how it works

Every star has a position and a speed. Each frame, gravity pulls it toward the middle, then it moves a tiny bit. Stars start at about the right speed to stay in a circle.

Stars close to the middle go around faster than the ones far out. That's what twists the arms into a spiral.

When you click, it adds a black hole that pulls on every star too. The stars don't pull on each other yet.

## run it

You need [Rust](https://rustup.rs).

```
git clone https://github.com/BatelAhmed/galaxy.git
cd galaxy
cargo run --release
```

Click to add a black hole. Press R to start over.

The window drawing is done with [macroquad](https://macroquad.rs).

## want to add

- pause and zoom
- stars pulling on each other
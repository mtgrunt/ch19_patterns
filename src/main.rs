// Ch. 19 — Patterns and Matching

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

fn describe_point(p: &Point) {
    match p {
        Point { x: 0, y: 0 } => println!("  origin"),
        Point { x, y: 0 }    => println!("  on x-axis at {x}"),
        Point { x: 0, y }    => println!("  on y-axis at {y}"),
        Point { x, y }       => println!("  at ({x}, {y})"),
    }
}

fn process_message(msg: Message) {
    match msg {
        Message::Quit => println!("  Quit"),
        Message::Move { x, y } => println!("  Move to ({x}, {y})"),
        Message::Write(text) => println!("  Write: {text}"),
        Message::ChangeColor(r, g, b) => println!("  Color: rgb({r}, {g}, {b})"),
    }
}

fn main() {
    // Struct destructuring
    println!("--- Struct patterns ---");
    for p in [Point { x: 0, y: 0 }, Point { x: 3, y: 0 }, Point { x: 0, y: 7 }, Point { x: 4, y: 5 }] {
        describe_point(&p);
    }

    // Enum destructuring
    println!("\n--- Enum patterns ---");
    process_message(Message::Move { x: 10, y: 20 });
    process_message(Message::Write(String::from("hello")));
    process_message(Message::ChangeColor(255, 128, 0));
    process_message(Message::Quit);

    // Guards and @ bindings
    println!("\n--- Guards and @ bindings ---");
    let numbers = [1, 5, 8, 12, 15, 20];
    for n in numbers {
        match n {
            x @ 1..=10 if x % 2 == 0 => println!("  {x} — even and small"),
            1..=10                    => println!("  {n} — odd and small"),
            x @ 11..=20              => println!("  {x} — large"),
            _                        => println!("  {n} — other"),
        }
    }

    // Tuple patterns
    println!("\n--- Tuple patterns ---");
    let pairs = [(0, 0), (1, 0), (0, 1), (3, 4)];
    for pair in pairs {
        match pair {
            (0, 0) => println!("  origin"),
            (x, 0) => println!("  x-axis at {x}"),
            (0, y) => println!("  y-axis at {y}"),
            (x, y) => println!("  ({x}, {y})"),
        }
    }

    // if let and while let
    println!("\n--- if let / while let ---");
    let favorite_color: Option<&str> = Some("blue");
    if let Some(color) = favorite_color {
        println!("  Favorite color: {color}");
    }

    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        println!("  popped: {top}");
    }

    // Destructuring in for loops
    println!("\n--- Destructuring in for ---");
    let pairs = vec![(0, 'a'), (1, 'b'), (2, 'c')];
    for (index, value) in &pairs {
        println!("  [{index}] = {value}");
    }
}

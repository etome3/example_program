// ============================================================
//  A COMPLETE TOUR OF RUST  —  beginner-friendly edition
//  Compile & run with:  rustc rust_tour.rs && ./rust_tour
//  (or)  cargo run  inside a Cargo project
// ============================================================

// ── 1. IMPORTS (the `use` keyword) ──────────────────────────
// Bring standard-library items into scope so we can refer to
// them by their short name instead of the full path.
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt; // formatting traits (Display, Debug, …)
use std::rc::Rc; // reference-counted smart pointer // interior-mutability wrapper

// ── 2. CONSTANTS & STATICS ──────────────────────────────────
// `const`  – value is inlined at every use site; no memory address.
const MAX_POINTS: u32 = 100_000; // underscores make big numbers readable

// `static` – lives for the whole program; has a fixed memory address.
static GREETING: &str = "Hello from a static string!";

// ── 3. ENUMS ────────────────────────────────────────────────
// Rust enums are "algebraic data types": each variant can carry
// its own data — much more powerful than C-style enums.

#[derive(Debug)] // auto-generate a {:?} printer
enum Shape {
    Circle(f64),                           // one unnamed field  (radius)
    Rectangle { width: f64, height: f64 }, // named fields
    Triangle(f64, f64, f64),               // three unnamed fields (sides)
}

impl Shape {
    // An associated function (method) that computes the area.
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rectangle {
                width: w,
                height: h,
            } => w * h,
            Shape::Triangle(a, b, c) => {
                // Heron's formula
                let s = (a + b + c) / 2.0;
                (s * (s - a) * (s - b) * (s - c)).sqrt()
            }
        }
    }
}

// ── 4. STRUCTS ──────────────────────────────────────────────
// A struct groups related data under one name.

#[derive(Debug, Clone)] // Debug = {:?} printing; Clone = .clone()
struct Point {
    x: f64,
    y: f64,
}

// `impl` blocks attach methods and associated functions to a type.
impl Point {
    // "Associated function" (no `self`) — called like Point::new(…)
    fn new(x: f64, y: f64) -> Self {
        Point { x, y } // shorthand when field name == variable name
    }

    // Method — takes &self (shared/immutable reference)
    fn distance_to(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

// Implement the Display trait so Point works with println!("{}", p)
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

// ── 5. TRAITS ───────────────────────────────────────────────
// Traits are like interfaces: they define shared behaviour that
// multiple types can implement.

trait Describable {
    fn describe(&self) -> String;

    // Default method — types can override this, but don't have to.
    fn shout(&self) -> String {
        self.describe().to_uppercase()
    }
}

struct Animal {
    name: String,
    legs: u32,
}

impl Describable for Animal {
    fn describe(&self) -> String {
        format!("{} has {} legs", self.name, self.legs)
    }
}

impl Describable for Point {
    fn describe(&self) -> String {
        format!("Point at {}", self) // uses our Display impl
    }
}

// ── 6. GENERICS ─────────────────────────────────────────────
// Write one function/struct that works for many types.

// `T: PartialOrd` is a "trait bound" — T must support < and >
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list.iter() {
        if item > largest {
            largest = item;
        }
    }
    largest
}

// A generic struct
#[derive(Debug)]
struct Pair<T> {
    first: T,
    second: T,
}

impl<T: fmt::Display + PartialOrd> Pair<T> {
    fn new(first: T, second: T) -> Self {
        Pair { first, second }
    }

    fn cmp_display(&self) {
        if self.first >= self.second {
            println!("  The largest is: {}", self.first);
        } else {
            println!("  The largest is: {}", self.second);
        }
    }
}

// ── 7. OPTION & RESULT  (error handling) ────────────────────
// Rust has NO null. Instead:
//   Option<T>  = Some(T) | None
//   Result<T,E> = Ok(T)  | Err(E)

fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 { None } else { Some(a / b) }
}

fn parse_and_double(s: &str) -> Result<i64, String> {
    s.trim()
        .parse::<i64>()
        .map(|n| n * 2)
        .map_err(|e| format!("Parse error: {}", e))
}

// ── 8. CLOSURES ─────────────────────────────────────────────
// Closures are anonymous functions that can capture their
// surrounding environment.

fn apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(f(x))
}

// ── 9. ITERATORS ────────────────────────────────────────────
// Iterators are lazy chains of transformations — zero-cost
// because they compile down to tight loops.

fn iterator_demo() {
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    let result: Vec<i32> = numbers
        .iter()
        .filter(|&&x| x % 2 == 0) // keep evens
        .map(|&x| x * x) // square them
        .collect(); // gather into a Vec

    println!("  Even squares: {:?}", result);

    // fold (reduce) — sum the squares
    let sum: i32 = result.iter().fold(0, |acc, &x| acc + x);
    println!("  Sum of even squares: {}", sum);

    // zip two iterators together
    let letters = vec!['a', 'b', 'c'];
    let zipped: Vec<_> = letters.iter().zip(1..=3).collect();
    println!("  Zipped: {:?}", zipped);
}

// ── 10. OWNERSHIP, BORROWING & LIFETIMES ────────────────────
// Rust's killer feature: memory safety without a garbage collector.

fn ownership_demo() {
    // --- Move semantics ---
    let s1 = String::from("hello");
    let s2 = s1; // s1 is MOVED into s2; s1 is now invalid
    // println!("{}", s1);    // ← would be a compile error!
    println!("  Moved string: {}", s2);

    // --- Clone (deep copy) ---
    let s3 = s2.clone();
    println!("  Cloned: {} and {}", s2, s3);

    // --- Borrowing (references) ---
    let len = calculate_length(&s3); // lend s3 to the function
    println!("  '{}' has length {}", s3, len); // s3 still usable

    // --- Mutable reference ---
    let mut mutable_string = String::from("hello");
    change(&mut mutable_string); // exactly ONE mutable borrow at a time
    println!("  After change: {}", mutable_string);

    // --- Slice (a borrowed view into a contiguous sequence) ---
    let sentence = String::from("hello world");
    let first_word = &sentence[0..5]; // a &str slice; no copy
    println!("  First word: {}", first_word);
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn change(s: &mut String) {
    s.push_str(", world!");
}

// A function demonstrating explicit lifetime annotations.
// The compiler needs to know that the returned reference lives
// at least as long as the shorter-lived of `x` and `y`.
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

// ── 11. SMART POINTERS ──────────────────────────────────────

fn smart_pointer_demo() {
    // Box<T> — heap allocation; single owner
    let boxed = Box::new(42);
    println!("  Boxed value: {}", boxed); // auto-deref

    // Rc<T> — reference-counted shared ownership (single thread)
    let shared = Rc::new(String::from("shared data"));
    let clone1 = Rc::clone(&shared);
    let clone2 = Rc::clone(&shared);
    println!(
        "  Rc count: {}, data: {}",
        Rc::strong_count(&shared),
        clone2
    );
    drop(clone1); // reduces count
    println!("  Rc count after drop: {}", Rc::strong_count(&shared));

    // RefCell<T> — borrow-check at RUNTIME instead of compile-time
    // (useful when you need interior mutability)
    let shared_vec = Rc::new(RefCell::new(vec![1, 2, 3]));
    let clone_a = Rc::clone(&shared_vec);
    clone_a.borrow_mut().push(4); // mutate through a shared Rc
    println!("  Interior-mutated vec: {:?}", shared_vec.borrow());
}

// ── 12. PATTERN MATCHING ────────────────────────────────────

fn pattern_matching_demo() {
    // match on a value
    let number = 7;
    let description = match number {
        1 => "one",
        2 | 3 | 5 => "a small prime",
        4 | 6 | 8 => "small composite",
        7..=19 => "between 7 and 19",
        _ => "something else", // _ is the wildcard
    };
    println!("  {} is {}", number, description);

    // Destructuring a tuple
    let point = (3, -2);
    match point {
        (0, 0) => println!("  Origin"),
        (x, 0) => println!("  On x-axis at {}", x),
        (0, y) => println!("  On y-axis at {}", y),
        (x, y) => println!("  Point at ({}, {})", x, y),
    }

    // if let — concise match for a single pattern
    let some_value: Option<i32> = Some(42);
    if let Some(v) = some_value {
        println!("  Got a value: {}", v);
    }

    // while let — loop while a pattern matches
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        print!("  Popped: {}  ", top);
    }
    println!();

    // Destructuring structs in a match
    let p = Point::new(1.0, 2.0);
    let Point { x, y } = p;
    println!("  Destructured: x={}, y={}", x, y);
}

// ── 13. CLOSURES & HIGHER-ORDER FUNCTIONS ───────────────────

fn closure_demo() {
    // Basic closure — captures `base` from the enclosing scope
    let base = 10;
    let add_base = |x| x + base;
    println!("  add_base(5) = {}", add_base(5));

    // Moving ownership into a closure with `move`
    let name = String::from("Alice");
    let greet = move || format!("Hello, {}!", name);
    // `name` has been moved; cannot use it here
    println!("  {}", greet());

    // Passing closures to functions
    println!("  apply_twice(+3, 7) = {}", apply_twice(|x| x + 3, 7));

    // Returning a closure from a function (must be boxed)
    let multiplier = make_multiplier(5);
    println!("  multiplier(6) = {}", multiplier(6));
}

fn make_multiplier(factor: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| x * factor)
}

// ── 14. STRINGS ─────────────────────────────────────────────
// Two main string types:
//   &str   — immutable view (borrowed)
//   String — owned, growable, heap-allocated

fn string_demo() {
    let literal: &str = "I'm a string slice";
    let mut owned: String = String::from("I'm an owned string");

    owned.push(' ');
    owned.push_str("with more text.");

    println!("  Literal : {}", literal);
    println!("  Owned   : {}", owned);

    // String formatting
    let formatted = format!("{} | length={}", owned, owned.len());
    println!("  Formatted: {}", formatted);

    // Iterating over chars (Rust strings are UTF-8)
    let word = "rust";
    let upper: String = word
        .chars()
        .map(|c| c.to_uppercase().next().unwrap())
        .collect();
    println!("  Uppercased: {}", upper);

    // Splitting and collecting
    let csv = "one,two,three,four";
    let parts: Vec<&str> = csv.split(',').collect();
    println!("  CSV parts: {:?}", parts);
}

// ── 15. COLLECTIONS ─────────────────────────────────────────

fn collections_demo() {
    // --- Vec<T> (dynamic array) ---
    let mut vec: Vec<i32> = Vec::new();
    for i in 0..5 {
        vec.push(i * i);
    }
    vec.sort_by(|a, b| b.cmp(a)); // sort descending
    println!("  Vec (desc): {:?}", vec);

    // --- HashMap<K, V> ---
    let mut scores: HashMap<&str, u32> = HashMap::new();
    scores.insert("Alice", 95);
    scores.insert("Bob", 82);
    scores.insert("Carol", 91);

    // entry API — insert only if key is absent
    scores.entry("Dave").or_insert(78);

    for (name, score) in &scores {
        println!("  {} → {}", name, score);
    }

    // --- Tuples ---
    let triple: (i32, f64, &str) = (42, 3.14, "hello");
    println!("  Tuple: {} | {} | {}", triple.0, triple.1, triple.2);

    // --- Arrays (fixed length, stack-allocated) ---
    let arr: [i32; 5] = [10, 20, 30, 40, 50];
    println!("  Array sum: {}", arr.iter().sum::<i32>());
}

// ── 16. ENUMS: Option & Result IN DEPTH ─────────────────────

fn error_handling_demo() {
    // --- Option chaining with ? operator (inside a function
    //     that returns Option or Result) ---
    fn double_first(v: &[i32]) -> Option<i32> {
        let first = v.first()?; // `?` returns None early if None
        Some(first * 2)
    }

    println!("  double_first([3,1,2]) = {:?}", double_first(&[3, 1, 2]));
    println!("  double_first([])      = {:?}", double_first(&[]));

    // --- Result and the ? operator ---
    fn risky(s: &str) -> Result<i64, String> {
        parse_and_double(s) // returns Err if parse fails; we propagate with ?
    }

    println!("  parse '21'  → {:?}", risky("21"));
    println!("  parse 'abc' → {:?}", risky("abc"));

    // --- unwrap_or / unwrap_or_else ---
    let val = divide(10.0, 0.0).unwrap_or(f64::INFINITY);
    println!("  10/0 with fallback = {}", val);

    // --- map / and_then (chaining) ---
    let result = divide(100.0, 4.0)
        .map(|x| x + 1.0)
        .and_then(|x| divide(x, 5.0));
    println!("  Chained option result: {:?}", result);
}

// ── 17. LOOPS & CONTROL FLOW ────────────────────────────────

fn control_flow_demo() {
    // loop — the most basic; can return a value
    let mut counter = 0;
    let loop_result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2;
        }
    };
    println!("  loop returned: {}", loop_result);

    // while
    let mut n = 1;
    while n < 128 {
        n *= 2;
    }
    println!("  First power of 2 ≥ 128: {}", n);

    // for with range
    let mut sum = 0;
    for i in 1..=100 {
        sum += i;
    }
    println!("  Sum 1..=100: {}", sum);

    // Labelled breaks for nested loops
    'outer: for x in 0..5 {
        for y in 0..5 {
            if x + y == 6 {
                println!("  Breaking outer at x={}, y={}", x, y);
                break 'outer;
            }
        }
    }

    // if / else if / else as an expression
    let score = 73;
    let grade = if score >= 90 {
        "A"
    } else if score >= 80 {
        "B"
    } else if score >= 70 {
        "C"
    } else {
        "F"
    };
    println!("  Grade for {}: {}", score, grade);
}

// ── 18. TRAITS: OPERATOR OVERLOADING ────────────────────────

use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Vec2 {
    x: f32,
    y: f32,
}

// Implement + for Vec2
impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, other: Vec2) -> Vec2 {
        Vec2 {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl fmt::Display for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({:.1}, {:.1})", self.x, self.y)
    }
}

// ── 19. TRAIT OBJECTS (dynamic dispatch) ────────────────────
// `dyn Trait` lets you store different types behind one pointer.

fn trait_objects_demo() {
    // A collection of things that implement Describable
    let describables: Vec<Box<dyn Describable>> = vec![
        Box::new(Animal {
            name: "Cat".into(),
            legs: 4,
        }),
        Box::new(Animal {
            name: "Spider".into(),
            legs: 8,
        }),
        Box::new(Point::new(0.0, 0.0)),
    ];

    for item in &describables {
        println!("  {}", item.describe());
    }
}

// ── 20. MODULES ─────────────────────────────────────────────
// In a real project these would be separate files, but you can
// also nest them inline.

mod math_utils {
    pub fn gcd(mut a: u64, mut b: u64) -> u64 {
        while b != 0 {
            let t = b;
            b = a % b;
            a = t;
        }
        a
    }

    pub fn lcm(a: u64, b: u64) -> u64 {
        a / gcd(a, b) * b
    }

    pub mod stats {
        pub fn mean(data: &[f64]) -> f64 {
            data.iter().sum::<f64>() / data.len() as f64
        }

        pub fn variance(data: &[f64]) -> f64 {
            let m = mean(data);
            data.iter().map(|x| (x - m).powi(2)).sum::<f64>() / data.len() as f64
        }
    }
}

// ── 21. ITERATORS: custom implementation ────────────────────

struct Fibonacci {
    curr: u64,
    next: u64,
}

impl Fibonacci {
    fn new() -> Self {
        Fibonacci { curr: 0, next: 1 }
    }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let new_next = self.curr + self.next;
        self.curr = self.next;
        self.next = new_next;
        Some(self.curr)
    }
}

// ── 22. TYPE ALIASES & NEWTYPE PATTERN ──────────────────────

type Meters = f64; // alias — same type, just a readable name

struct Kilograms(f64); // newtype — a distinct type wrapping f64

impl fmt::Display for Kilograms {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}kg", self.0)
    }
}

// ── 23. ENUMS AS STATE MACHINES ─────────────────────────────

#[derive(Debug)]
enum TrafficLight {
    Red,
    Yellow,
    Green,
}

impl TrafficLight {
    fn next(&self) -> TrafficLight {
        match self {
            TrafficLight::Red => TrafficLight::Green,
            TrafficLight::Green => TrafficLight::Yellow,
            TrafficLight::Yellow => TrafficLight::Red,
        }
    }

    fn duration_secs(&self) -> u32 {
        match self {
            TrafficLight::Red => 60,
            TrafficLight::Yellow => 5,
            TrafficLight::Green => 45,
        }
    }
}

// ── 24. UNSAFE RUST (tiny controlled example) ────────────────
// `unsafe` unlocks raw pointer manipulation and FFI.
// Use sparingly and only when you know what you're doing!

fn unsafe_demo() {
    let x = 42_i32;
    let raw_ptr: *const i32 = &x; // create a raw pointer
    let value = unsafe { *raw_ptr }; // dereference inside unsafe block
    println!("  Raw pointer read: {}", value);
}

// ────────────────────────────────────────────────────────────
//  MAIN — run all the demos
// ────────────────────────────────────────────────────────────
fn main() {
    println!("{:.20}", std::f64::consts::PI);
    println!("=== 1. CONSTANTS & STATICS ===");
    println!("  MAX_POINTS = {}", MAX_POINTS);
    println!("  {}", GREETING);

    println!("\n=== 2. PRIMITIVE TYPES ===");
    // Integers: i8/i16/i32/i64/i128/isize  and  u8/u16/u32/u64/u128/usize
    let integer: i32 = -42;
    let unsigned: u64 = 1_000_000;
    let float: f64 = 3.14159;
    let boolean: bool = true;
    let character: char = '🦀'; // Rust chars are Unicode scalar values
    println!(
        "  i32={}, u64={}, f64={}, bool={}, char={}",
        integer, unsigned, float, boolean, character
    );

    // Type casting with `as`
    let as_float = integer as f64;
    println!("  {} as f64 = {}", integer, as_float);

    println!("\n=== 3. ENUMS ===");
    let shapes: Vec<Shape> = vec![
        Shape::Circle(5.0),
        Shape::Rectangle {
            width: 4.0,
            height: 6.0,
        },
        Shape::Triangle(3.0, 4.0, 5.0),
    ];
    for s in &shapes {
        println!("  {:?} → area = {:.2}", s, s.area());
    }

    println!("\n=== 4. STRUCTS & METHODS ===");
    let origin = Point::new(0.0, 0.0);
    let p = Point::new(3.0, 4.0);
    println!("  {} to {} = {:.2}", origin, p, origin.distance_to(&p));

    println!("\n=== 5. TRAITS ===");
    let cat = Animal {
        name: "Cat".into(),
        legs: 4,
    };
    println!("  {}", cat.describe());
    println!("  {}", cat.shout()); // default method

    println!("\n=== 6. GENERICS ===");
    let numbers = vec![34, 50, 25, 100, 65];
    println!("  Largest number: {}", largest(&numbers));
    let words = vec!["apple", "orange", "banana"];
    println!("  Largest word: {}", largest(&words));
    let pair = Pair::new(5, 10);
    pair.cmp_display();

    println!("\n=== 7. OWNERSHIP, BORROWING & LIFETIMES ===");
    ownership_demo();
    let s1 = String::from("long string");
    let result;
    {
        let s2 = String::from("xy");
        result = longest(s1.as_str(), s2.as_str());
        println!("  longest = {}", result);
    }

    println!("\n=== 8. PATTERN MATCHING ===");
    pattern_matching_demo();

    println!("\n=== 9. CLOSURES ===");
    closure_demo();

    println!("\n=== 10. ITERATORS ===");
    iterator_demo();

    println!("\n=== 11. STRINGS ===");
    string_demo();

    println!("\n=== 12. COLLECTIONS ===");
    collections_demo();

    println!("\n=== 13. OPTION & RESULT ===");
    error_handling_demo();

    println!("\n=== 14. CONTROL FLOW ===");
    control_flow_demo();

    println!("\n=== 15. OPERATOR OVERLOADING ===");
    let a = Vec2 { x: 1.0, y: 2.0 };
    let b = Vec2 { x: 3.0, y: -1.0 };
    println!("  {} + {} = {}", a, b, a + b);

    println!("\n=== 16. TRAIT OBJECTS (dyn) ===");
    trait_objects_demo();

    println!("\n=== 17. MODULES ===");
    println!("  gcd(48, 18) = {}", math_utils::gcd(48, 18));
    println!("  lcm(12, 18) = {}", math_utils::lcm(12, 18));
    let data = vec![2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
    println!("  mean     = {}", math_utils::stats::mean(&data));
    println!("  variance = {:.2}", math_utils::stats::variance(&data));

    println!("\n=== 18. CUSTOM ITERATOR (Fibonacci) ===");
    let fibs: Vec<u64> = Fibonacci::new().take(10).collect();
    println!("  First 10 Fibonacci: {:?}", fibs);
    let fib_sum: u64 = Fibonacci::new().take(20).sum();
    println!("  Sum of first 20:    {}", fib_sum);

    println!("\n=== 19. TYPE ALIASES & NEWTYPE ===");
    let distance: Meters = 100.0;
    println!("  Distance: {}m", distance);
    let weight = Kilograms(73.5);
    println!("  Weight: {}", weight);

    println!("\n=== 20. SMART POINTERS ===");
    smart_pointer_demo();

    println!("\n=== 21. STATE MACHINE ENUM ===");
    let mut light = TrafficLight::Red;
    for _ in 0..6 {
        println!("  {:?} — {}s", light, light.duration_secs());
        light = light.next();
    }

    println!("\n=== 22. UNSAFE RUST ===");
    unsafe_demo();

    println!("\n=== 23. SHADOWING & BLOCK EXPRESSIONS ===");
    // A variable can be re-declared ("shadowed") in the same scope.
    let x = 5;
    let x = x + 1; // shadows the first `x`
    let x = {
        // blocks are expressions; last line is value
        let y = 3;
        x * y // no semicolon → this is the value of the block
    };
    println!("  Shadowed x = {}", x); // 18

    println!("\n✅  Tour complete! Every section compiled & ran successfully.");
}

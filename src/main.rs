use std::f32::consts::PI;

// trait Display {
//     fn display(&self) -> String;
// }
//
//
// struct Point {
//     x: i32,
//     y: i32,
// }

// impl Point {
//     fn new(x: i32, y: i32) -> Self {
//         Self { x, y }
//     }
// }
//
// impl Display for Point {
//     fn display(&self) -> String {
//         format!("Point(x: {}, y: {})", self.x, self.y)
//     }
// }
//
// struct Circle {
//     x: i32,
//     y: i32,
//     r: u32
// }
//
// impl Circle {
//     fn new(x: i32, y: i32, r: u32) -> Self {
//         Self { x, y, r }
//     }
//
//     fn area(&self) -> f32 {
//         PI * self.r.pow(2) as f32
//     }
// }
//
// impl Display for Circle {
//     fn display(&self) -> String {
//         format!("Circle(x: {}, y: {}, area: {})", self.x, self.y, self.area())
//     }
// }
//
// fn point_display(item: &impl Display) {
//     println!("{}", item.display());
// }
//
// fn main() {
//     let point = Point::new(5, 10);
//     let circle = Circle::new(15, 25, 13);
//
//     point_display(&point);
//     point_display(&circle);
// }

trait Logger {
    fn log(&self, message: &str);
}

struct ConsoleLogger;

impl Logger for ConsoleLogger {
    fn log(&self, message: &str) {
        println!("Logging to CONSOLE: {}", message);
    }
}

struct FileLogger;

impl Logger for FileLogger {
    fn log(&self, message: &str) {
        println!("Logging to FILE: {}", message);
    }
}

fn log_message(logger: &impl Logger, message: &str) {
    logger.log(message);
}

fn log_multiple_with_dyn(items: &[&dyn Logger]) {
    for item in items {
        item.log("This is a log message");
    }
}

fn main() {
    let console_logger = ConsoleLogger;
    let file_logger = FileLogger;

    log_message(&console_logger, "Mostrando log no console");
    log_message(&file_logger, "Anotando log no documento");
    log_multiple_with_dyn(&[&console_logger, &file_logger]);
}

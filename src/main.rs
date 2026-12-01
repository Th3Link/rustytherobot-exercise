fn main() {
    println!("Hello, world!");
    let robot = Robot::new(10);
    robot.hello();
}

struct Robot {
    id: i32,
    x: i32,
    y: u32,
}

impl Robot {
    fn new(id: i32) -> Self {
        Self { id, x: 0, y: 0 }
    }
    fn hello(&self) {
        println!("Hi my id is {}, I am on ({}/{})", self.id, self.x, self.y)
    }
}

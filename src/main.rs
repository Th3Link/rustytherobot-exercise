fn main() {
    println!("Hello, world!");
    let mut robot = Robot::new(10);
    robot.hello();
    robot.move_up();
    Robot::move_down(&mut robot);
    robot.move_right();
    robot.move_left();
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

    fn move_up(&mut self) {
        self.y += 1;
    }
    fn move_down(&mut self) {
        self.y -= 1;
    }
    fn move_right(&mut self) {
        self.x += 1;
    }
    fn move_left(&mut self) {
        self.x -= 1;
    }
}

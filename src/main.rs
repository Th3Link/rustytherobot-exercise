fn main() {
    println!("Hello, world!");
    let mut robot = Robot::new(10);
    robot.hello();
    robot.move_robot(Direction::Up);
    Robot::move_robot(&mut robot, Direction::Down);
    robot.move_robot(Direction::Right);
    robot.move_robot(Direction::Left);
}

#[derive(PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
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

    fn move_robot(&mut self, direction: Direction) {
        if direction == Direction::Up {
            self.y += 1;
        } else if direction == Direction::Down {
            self.y -= 1;
        } else if direction == Direction::Left {
            self.x -= 1;
        } else if direction == Direction::Right {
            self.x += 1;
        }
    }
}

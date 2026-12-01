fn main() {
    println!("Hello, world!");
    let mut robot = Robot::new(10);
    robot.hello();
    robot.move_robot(Direction::Up(3));
    robot.hello();
    Robot::move_robot(&mut robot, Direction::Down);
    robot.hello();
    robot.move_robot(Direction::Right);
    robot.hello();
    robot.move_robot(Direction::Left);
    robot.hello();
}

#[derive(PartialEq)]
enum Direction {
    Up(i32),
    Down,
    Left,
    Right,
}

struct Robot {
    id: i32,
    x: i32,
    y: i32,
}

impl Robot {
    fn new(id: i32) -> Self {
        Self { id, x: 0, y: 0 }
    }
    fn hello(&self) {
        println!("Hi my id is {}, I am on ({}/{})", self.id, self.x, self.y)
    }

    fn move_robot(&mut self, direction: Direction) {
        if let Direction::Up(step) = direction {
            self.y += step;
        } else if direction == Direction::Down {
            self.y -= 1;
        } else if direction == Direction::Left {
            self.x -= 1;
        } else if direction == Direction::Right {
            self.x += 1;
        }
    }
}

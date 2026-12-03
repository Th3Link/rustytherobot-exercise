fn main() {
    println!("Hello, world!");
    let mut robot = Robot::new(10);
    let mut robot2 = Robot::new(11);
    robot.hello();
    robot2.hello();
    let _ = robot
        .move_robot(Direction::Up(4), &robot2)
        .inspect_err(|e| println!("Received Error: {e:?}"));
    let _ = robot2
        .move_robot(Direction::Up(4), &robot)
        .inspect_err(|e| println!("Received Error: {e:?}"));
    let _ = robot
        .move_robot(Direction::Up(3), &robot2)
        .inspect_err(|e| println!("Received Error: {e:?}"));
    let _ = robot2
        .move_robot(Direction::Up(3), &robot)
        .inspect_err(|e| println!("Received Error: {e:?}"));
    robot.hello();
    let _ = Robot::move_robot(&mut robot, Direction::Down, &robot2);
    robot.hello();
    let _ = robot.move_robot(Direction::Right, &robot2);
    robot.hello();
    robot.charge();
    let _ = robot.move_robot(Direction::Left, &robot2);
    robot.hello();
}

#[derive(Debug)]
enum MovementError {
    TooFar,
    WouldCollide,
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
    position: (i32, i32),
    battery_level: i32,
}

impl Robot {
    fn new(id: i32) -> Self {
        Self {
            id,
            position: (0, 0),
            battery_level: 200,
        }
    }
    fn hello(&self) {
        println!(
            "Hi my id is {}, I am on ({}/{}). My battery level is at {}",
            self.id, self.position.0, self.position.1, self.battery_level
        )
    }

    fn move_robot(
        &mut self,
        direction: Direction,
        other_robot: &Robot,
    ) -> Result<(), MovementError> {
        self.would_collide(&direction, other_robot)?;
        match direction {
            Direction::Up(step) => {
                if step > 3 {
                    return Err(MovementError::TooFar);
                }
                self.position.1 += step;
                self.battery_level -= step;
            }
            Direction::Down => {
                self.position.1 -= 1;
                self.battery_level -= 1;
            }
            Direction::Left => {
                self.position.0 -= 1;
                self.battery_level -= 1;
            }
            Direction::Right => {
                self.position.0 += 1;
                self.battery_level -= 1;
            }
        }
        Ok(())
    }

    fn charge(&mut self) {
        self.battery_level = 200;
    }

    fn would_collide(
        &self,
        direction: &Direction,
        other_robot: &Robot,
    ) -> Result<(), MovementError> {
        let mut position = self.position;

        match direction {
            Direction::Up(step) => {
                position.1 += step;
            }
            Direction::Down => {
                position.1 -= 1;
            }
            Direction::Left => {
                position.0 -= 1;
            }
            Direction::Right => {
                position.0 += 1;
            }
        }

        if position == other_robot.position {
            Err(MovementError::WouldCollide)
        } else {
            Ok(())
        }
    }
}

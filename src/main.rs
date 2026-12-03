mod robot;
mod world;

use robot::{Direction, Robot};
use world::Wall;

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

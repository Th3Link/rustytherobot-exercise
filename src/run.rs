use crate::robot::{Direction, Movable, Robot};
use tracing::{info, warn};

pub fn run() {
    info!("Hello, world!");
    let mut robot = Robot::new(10, String::from("Rusty"));
    let mut robot2 = Robot::new(11, String::from("Walle"));
    info!(robot = ?robot, "this is the robot");
    info!("{robot2}");
    let _ = robot
        .move_robot(Direction::Up(4), Some(&robot2))
        .inspect_err(|e| warn!("Received Error: {e:?}"));
    let _ = robot2
        .move_robot(Direction::Up(4), Some(&robot))
        .inspect_err(|e| warn!("Received Error: {e:?}"));
    let _ = robot
        .move_robot(Direction::Up(3), Some(&robot2))
        .inspect_err(|e| warn!("Received Error: {e:?}"));
    let _ = robot2
        .move_robot(Direction::Up(3), Some(&robot))
        .inspect_err(|e| warn!("Received Error: {e:?}"));
    info!("{robot}");
    robot.rename(String::from("RustyTwo"));
    let _ = Robot::move_robot(&mut robot, Direction::Down, Some(&robot2));
    info!("{robot}");
    let _ = robot.move_robot(Direction::Right, Some(&robot2));
    info!("{robot}");
    robot.charge();
    let _ = robot.move_robot(Direction::Left, Some(&robot2));
    info!("{robot}");
}

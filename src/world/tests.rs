use super::*;
use crate::robot::MAX_BATTERY_LEVEL;

fn deplete_battery(robot: &mut Robot) {
    for _ in 0..(MAX_BATTERY_LEVEL / 2) {
        robot.move_robot(&Direction::Up { steps: 1 }).ok();
        robot.move_robot(&Direction::Down).ok();
    }
}

#[test]
fn move_robot_no_obsacle() {
    const ROBOT_NAME: &str = "TR1";
    let mut world = World::default();
    world
        .robots
        .push(Robot::new(ROBOT_NAME, &Position { x: 2, y: 2 }));

    world.move_robot(ROBOT_NAME, &Direction::Down).unwrap();
    assert_eq!(
        world.find_robot(ROBOT_NAME).unwrap().position(),
        Position { x: 2, y: 1 }
    );

    world.move_robot(ROBOT_NAME, &Direction::Left).unwrap();
    assert_eq!(
        world.find_robot(ROBOT_NAME).unwrap().position(),
        Position { x: 1, y: 1 }
    );

    world
        .move_robot(ROBOT_NAME, &Direction::Up { steps: 3 })
        .unwrap();
    assert_eq!(
        world.find_robot(ROBOT_NAME).unwrap().position(),
        Position { x: 1, y: 4 }
    );

    world.move_robot(ROBOT_NAME, &Direction::Right).unwrap();
    assert_eq!(
        world.find_robot(ROBOT_NAME).unwrap().position(),
        Position { x: 2, y: 4 }
    );
}

#[test]
fn move_robot_collision() {
    const ROBOT_NAME: &str = "TR1";
    let mut world = World::default();
    world
        .robots
        .push(Robot::new(ROBOT_NAME, &Position { x: 2, y: 2 }));
    world.tiles.insert(Position { x: 2, y: 4 }, Tile::Wall);

    assert!(matches!(
        world.move_robot(ROBOT_NAME, &Direction::Up { steps: 3 }),
        Err(Error::TileOccupied)
    ));

    assert!(matches!(
        world.move_robot(ROBOT_NAME, &Direction::Up { steps: 2 }),
        Err(Error::TileOccupied)
    ));

    assert!(matches!(
        world.move_robot(ROBOT_NAME, &Direction::Up { steps: 1 }),
        Ok(())
    ));
}

#[test]
fn move_robot_robot_collision() {
    const ROBOT_NAME1: &str = "TR1";
    const ROBOT_NAME2: &str = "TR2";
    let mut world = World::default();
    world
        .robots
        .push(Robot::new(ROBOT_NAME1, &Position { x: 2, y: 2 }));

    world
        .robots
        .push(Robot::new(ROBOT_NAME2, &Position { x: 5, y: 2 }));

    assert!(matches!(
        world.move_robot(ROBOT_NAME1, &Direction::Right),
        Ok(())
    ));

    assert!(matches!(
        world.move_robot(ROBOT_NAME2, &Direction::Left),
        Ok(())
    ));

    assert!(matches!(
        world.move_robot(ROBOT_NAME1, &Direction::Right),
        Err(Error::TileOccupied)
    ));

    assert!(matches!(
        world.move_robot(ROBOT_NAME2, &Direction::Left),
        Err(Error::TileOccupied)
    ));
}

#[test]
// This test was not in the solution video, buts its straight forward from the other tests
fn move_robot_charging_test() {
    const ROBOT_NAME1: &str = "TR1";
    let mut world = World::default();
    world
        .robots
        .push(Robot::new(ROBOT_NAME1, &Position { x: 2, y: 2 }));

    for _ in 0..99 {
        assert!(matches!(
            world.move_robot(ROBOT_NAME1, &Direction::Right),
            Ok(())
        ));
        assert!(matches!(
            world.move_robot(ROBOT_NAME1, &Direction::Left),
            Ok(())
        ));
    }

    world.tiles.insert(Position { x: 4, y: 2 }, Tile::Chargepad);

    assert!(matches!(
        world.move_robot(ROBOT_NAME1, &Direction::Right),
        Ok(())
    )); // battery_level 1
    assert!(matches!(
        world.move_robot(ROBOT_NAME1, &Direction::Right),
        Ok(())
    )); // step 200 charging
    assert!(matches!(
        world.move_robot(ROBOT_NAME1, &Direction::Left),
        Ok(())
    )); // step 1 still charginng
    assert!(matches!(
        world.move_robot(ROBOT_NAME1, &Direction::Left),
        Ok(())
    )); // step 2

    for _ in 0..99 {
        assert!(matches!(
            world.move_robot(ROBOT_NAME1, &Direction::Left),
            Ok(())
        ));
        assert!(matches!(
            world.move_robot(ROBOT_NAME1, &Direction::Right),
            Ok(())
        ));
    }
    assert!(matches!(
        world.move_robot(ROBOT_NAME1, &Direction::Left),
        Ok(())
    ));
    assert!(matches!(
        world.move_robot(ROBOT_NAME1, &Direction::Up { steps: 1 }),
        Err(Error::MovementError(_))
    ));
}

#[test]
fn new_tiles() {
    let config = Config::default();
    let width = config.world_size_x;
    let height = config.world_size_y;
    let world = World::new(config);

    for x in 0..width {
        assert_eq!(*world.tiles.get(&Position { x, y: 0 }).unwrap(), Tile::Wall);
        assert_eq!(
            *world.tiles.get(&Position { x, y: height - 1 }).unwrap(),
            Tile::Wall
        );
    }

    for y in 0..height {
        assert_eq!(*world.tiles.get(&Position { x: 0, y }).unwrap(), Tile::Wall);
        assert_eq!(
            *world.tiles.get(&Position { x: width - 1, y }).unwrap(),
            Tile::Wall
        );
    }
}

#[test]
fn transfer_charge_distributes_energy() {
    let mut world = World::default();

    let source = Robot::new("source", &Position { x: 0, y: 0 });
    let mut first = Robot::new("first", &Position { x: 1, y: 0 });
    let second = Robot::new("second", &Position { x: 0, y: 1 });
    let mut distant = Robot::new("distant", &Position { x: 3, y: 3 });

    deplete_battery(&mut first);
    deplete_battery(&mut distant);

    world.robots.extend([source, first, second, distant]);

    let expected = MAX_BATTERY_LEVEL / 4;

    assert!(world.transfer_charge("source").is_ok());

    assert_eq!(
        world.find_robot("source").unwrap().battery_level(),
        MAX_BATTERY_LEVEL - expected
    );
    assert_eq!(world.find_robot("first").unwrap().battery_level(), expected);
    assert_eq!(
        world.find_robot("second").unwrap().battery_level(),
        MAX_BATTERY_LEVEL
    );
    assert_eq!(world.find_robot("distant").unwrap().battery_level(), 0);
}

#[test]
fn transfer_charge_edge_cases() {
    let mut world = World::default();
    world
        .robots
        .push(Robot::new("source", &Position::default()));

    assert!(matches!(
        world.transfer_charge("unknown"),
        Err(Error::RobotNotExisting(name)) if name == "unknown"
    ));

    assert!(world.transfer_charge("source").is_ok());
    assert_eq!(
        world.find_robot("source").unwrap().battery_level(),
        crate::robot::MAX_BATTERY_LEVEL
    );
}

#[test]
fn attack_robot_damages_adjacent_robots() {
    let mut world = World::default();

    world.robots.extend([
        Robot::new("attacker", &Position::default()),
        Robot::new("first", &Position { x: 1, y: 0 }),
        Robot::new("second", &Position { x: 0, y: 1 }),
        Robot::new("distant", &Position { x: 3, y: 3 }),
    ]);
    let health = world.find_robot("first").unwrap().health();
    let battery = world.find_robot("attacker").unwrap().battery_level();

    assert!(world.attack_robot("attacker", 10).is_ok());

    let attacker = world.find_robot("attacker").unwrap();
    let first = world.find_robot("first").unwrap();
    let second = world.find_robot("second").unwrap();
    let distant = world.find_robot("distant").unwrap();

    assert!(first.health() < health);
    assert_eq!(first.health(), second.health());
    assert_eq!(distant.health(), health);
    assert_eq!(attacker.health(), health);
    assert!(attacker.battery_level() < battery);
}

#[test]
fn attack_robot_edge_cases() {
    let mut world = World::default();
    world.robots.extend([
        Robot::new("attacker", &Position::default()),
        Robot::new("target", &Position { x: 1, y: 0 }),
    ]);
    let health = world.find_robot("target").unwrap().health();
    assert!(matches!(
        world.attack_robot("unknown", 10),
        Err(Error::RobotNotExisting(name)) if name == "unknown"
    ));
    assert!(world.attack_robot("attacker", 0).is_ok());
    assert_eq!(world.find_robot("target").unwrap().health(), health);

    deplete_battery(world.find_robot_mut("attacker").unwrap());

    assert!(world.attack_robot("attacker", 10).is_ok());
    assert_eq!(world.find_robot("target").unwrap().health(), health);

    world
        .find_robot_mut("attacker")
        .unwrap()
        .charge(MAX_BATTERY_LEVEL as i32);

    assert!(world.attack_robot("attacker", u32::MAX).is_ok());
}
#[test]
fn repair_robot_repairs_adjacent_robots() {
    let mut world = World::default();

    world.robots.extend([
        Robot::new("repairer", &Position::default()),
        Robot::new("first", &Position { x: 1, y: 0 }),
        Robot::new("second", &Position { x: 0, y: 1 }),
        Robot::new("distant", &Position { x: 3, y: 3 }),
    ]);

    for robot in &mut world.robots {
        robot.take_damage(20);
    }

    let health = world.find_robot("first").unwrap().health();
    let battery = world.find_robot("repairer").unwrap().battery_level();

    assert!(world.repair_robot("repairer").is_ok());

    let repairer = world.find_robot("repairer").unwrap();
    let first = world.find_robot("first").unwrap();
    let second = world.find_robot("second").unwrap();
    let distant = world.find_robot("distant").unwrap();

    assert!(first.health() > health);
    assert_eq!(first.health(), second.health());
    assert_eq!(distant.health(), health);
    assert_eq!(repairer.health(), health);
    assert!(repairer.battery_level() < battery);
}

#[test]
fn repair_robot_edge_cases() {
    let mut world = World::default();

    world.robots.extend([
        Robot::new("repairer", &Position::default()),
        Robot::new("target", &Position { x: 1, y: 0 }),
    ]);

    let health = world.find_robot("target").unwrap().health();

    assert!(matches!(
        world.repair_robot("unknown"),
        Err(Error::RobotNotExisting(name)) if name == "unknown"
    ));

    // Repair an undamaged robot
    assert!(world.repair_robot("repairer").is_ok());
    assert_eq!(world.find_robot("target").unwrap().health(), health);

    // Repair without sufficient energy
    world.find_robot_mut("target").unwrap().take_damage(20);
    deplete_battery(world.find_robot_mut("repairer").unwrap());

    let damaged_health = world.find_robot("target").unwrap().health();

    assert!(world.repair_robot("repairer").is_err());
    assert_eq!(world.find_robot("target").unwrap().health(), damaged_health);
}

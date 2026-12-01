//! simulation of one game

use bevy_ecs::{prelude::*, schedule::SingleThreadedExecutor};

/// player commands
#[derive(Debug, Clone)]
pub enum GameCommand {}

/// commands waiting for the next tick
#[derive(Resource, Default)]
struct PendingCommands(Vec<GameCommand>);

#[derive(Resource, Default)]
struct Tick(u64);

/// simulation of one game
pub struct Engine {
    world: World,
    schedule: Schedule,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub fn new() -> Self {
        let mut world = World::new();
        world.init_resource::<Tick>();
        world.init_resource::<PendingCommands>();

        let mut schedule = Schedule::default();
        schedule.set_executor(SingleThreadedExecutor::new());
        schedule.add_systems((advance_tick, apply_commands).chain());

        Self { world, schedule }
    }

    /// add this command to the pending commands
    pub fn push_command(&mut self, cmd: GameCommand) {
        self.world.resource_mut::<PendingCommands>().0.push(cmd);
    }

    /// simulate one tick
    pub fn tick(&mut self) {
        self.schedule.run(&mut self.world);
        self.world.clear_trackers();
    }
}

fn advance_tick(mut tick: ResMut<Tick>) {
    tick.0 += 1;
}

fn apply_commands(mut commands: ResMut<PendingCommands>) {
    for cmd in commands.0.drain(..) {
        match cmd {
            _ => print!("nothing yet")
        }
    }
}

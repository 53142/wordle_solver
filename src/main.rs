mod wordle_simulator;

use bevy::prelude::*;

use crate::wordle_simulator::WordleSimulator;

fn main() {
    App::new()
        .add_systems(Startup, setup)
        .add_plugins(DefaultPlugins)
        .run();
}

fn setup() {
    let mut a = WordleSimulator::new();
    println!("{} {}", a.word, a.guesses);
    println!("{:?}", a.guess(["a", "b", "c", "d", "e"]));
    println!("{} {} {:?}", a.word, a.guesses, a.results);
}
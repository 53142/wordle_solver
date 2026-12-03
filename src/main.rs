mod wordle_simulator;
mod wordle_solver;
mod wordle_words;
mod models;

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
    a.set_word("llama").unwrap();
    println!("{} {}", a.word, a.guesses);
    println!("{:?}", a.guess(["l", "l", "a", "m", "a"]));
    println!("{} {} {:?}", a.word, a.guesses, a.results);
}
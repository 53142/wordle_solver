mod models;
mod wordle_simulator;
mod wordle_solver;
mod wordle_words;

use bevy::prelude::*;

use crate::wordle_simulator::WordleSimulator;

fn main() {
    App::new()
        .add_systems(Startup, setup)
        .add_plugins(DefaultPlugins)
        .run();
}

fn setup() {
    // let mut a = WordleSimulator::new();
    // a.set_word("llama").unwrap();
    // println!("{} {}", a.word, a.guesses);
    // println!("{:?}", a.guess(["l", "l", "a", "m", "a"]));
    // println!("{} {} {:?}", a.word, a.guesses, a.results);

    let mut wordle_solver = wordle_solver::WordleSolver::new();

    println!("{}", wordle_solver.get_optimal_wordle_word());

    let _ = wordle_solver.add_result([
        ('s', Some(models::WordleLetterResult::NotInWord)),
        ('a', Some(models::WordleLetterResult::NotInWord)),
        ('l', Some(models::WordleLetterResult::CorrectSpot)),
        ('e', Some(models::WordleLetterResult::NotInWord)),
        ('t', Some(models::WordleLetterResult::CorrectSpot)),
    ]);

    println!("{}", wordle_solver.get_optimal_wordle_word());

    let _ = wordle_solver.add_result([
        ('m', Some(models::WordleLetterResult::NotInWord)),
        ('u', Some(models::WordleLetterResult::NotInWord)),
        ('l', Some(models::WordleLetterResult::CorrectSpot)),
        ('c', Some(models::WordleLetterResult::NotInWord)),
        ('t', Some(models::WordleLetterResult::CorrectSpot)),
    ]);

    println!("{}", wordle_solver.get_optimal_wordle_word());
}

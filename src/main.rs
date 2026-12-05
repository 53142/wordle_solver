mod models;
mod wordle_simulator;
mod wordle_solver;
mod wordle_words;

use bevy::prelude::*;

use crate::{models::WordleLetterResult, wordle_solver::Guess};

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

    println!("{:?}", wordle_solver.get_optimal_wordle_word());

    wordle_solver
        .add_guess(Guess::new(
            ['s', 'a', 'l', 'e', 't'],
            [
                WordleLetterResult::IncorrectSpot,
                WordleLetterResult::NotInWord,
                WordleLetterResult::NotInWord,
                WordleLetterResult::IncorrectSpot,
                WordleLetterResult::NotInWord,
            ],
        ))
        .unwrap();
    println!("{:?}", wordle_solver.get_optimal_wordle_word());

    wordle_solver
        .add_guess(Guess::new(
            ['b', 'e', 'c', 'k', 's'],
            [
                WordleLetterResult::NotInWord,
                WordleLetterResult::IncorrectSpot,
                WordleLetterResult::IncorrectSpot,
                WordleLetterResult::NotInWord,
                WordleLetterResult::CorrectSpot,
            ],
        ))
        .unwrap();
    println!("{:?}", wordle_solver.get_optimal_wordle_word());

    wordle_solver
        .add_guess(Guess::new(
            ['c', 'h', 'e', 'f', 's'],
            [
                WordleLetterResult::CorrectSpot,
                WordleLetterResult::NotInWord,
                WordleLetterResult::CorrectSpot,
                WordleLetterResult::NotInWord,
                WordleLetterResult::CorrectSpot,
            ],
        ))
        .unwrap();
    println!("{:?}", wordle_solver.get_optimal_wordle_word());

    wordle_solver
        .add_guess(Guess::new(
            ['c', 'o', 'e', 'd', 's'],
            [
                WordleLetterResult::CorrectSpot,
                WordleLetterResult::NotInWord,
                WordleLetterResult::CorrectSpot,
                WordleLetterResult::NotInWord,
                WordleLetterResult::CorrectSpot,
            ],
        ))
        .unwrap();
    println!("{:?}", wordle_solver.get_optimal_wordle_word());

    wordle_solver
        .add_guess(Guess::new(
            ['c', 'r', 'e', 'm', 's'],
            [
                WordleLetterResult::CorrectSpot,
                WordleLetterResult::CorrectSpot,
                WordleLetterResult::CorrectSpot,
                WordleLetterResult::NotInWord,
                WordleLetterResult::CorrectSpot,
            ],
        ))
        .unwrap();
    println!("{:?}", wordle_solver.get_optimal_wordle_word());
}

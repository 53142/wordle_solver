// A simple file to simulate the wordle game to easily test the program

use rand::Rng;

use crate::{models::WordleLetterResult, wordle_words::WORDLE_WORDS};

pub struct WordleSimulator {
    pub word: &'static str,
    pub guesses: u8,
    pub results: [[Option<WordleLetterResult>; 5]; 6], // 5 letters in each guess and there are 6 guesses
}

impl WordleSimulator {
    pub fn new() -> Self {
        Self {
            word: Self::get_random_valid_wordle_word(),
            guesses: 0,
            results: [[None; 5]; 6],
        }
    }

    pub fn set_word(&mut self, word: &'static str) -> Result<(), &str> {
        if word.len() != 5 {
            return Err("Word must be exactly 5 characters");
        }

        self.word = word;
        Ok(())
    }

    fn get_random_valid_wordle_word() -> &'static str {
        let words: Vec<&str> = WORDLE_WORDS.trim().lines().collect();
        words[rand::thread_rng().gen_range(0..words.len())]
    }

    // Returns the result of the guess made and updates the overall results var based on the guess result
    pub fn guess(&mut self, guess: [&str; 5]) -> [Option<WordleLetterResult>; 5] {
        let mut result = [Some(WordleLetterResult::NotInWord); 5];

        let answer: Vec<char> = self.word.to_ascii_lowercase().chars().collect();

        let guess: Vec<char> = guess
            .iter()
            .map(|l| {
                l.to_ascii_lowercase()
                    .chars()
                    .next()
                    .expect("Invalid guess")
            })
            .collect();

        // Stores number of remaining letters in the wordle answer that don't immediately match
        // Helpful for ensuring that the correct number of spots are set to Incorrectt
        let mut remaining = [0u8; 26];

        // Determine results

        // Do 1st pass for checking the correct spots
        for i in 0..5 {
            if guess[i] == answer[i] {
                result[i] = Some(WordleLetterResult::CorrectSpot);
            } else {
                // Add the letter that isn't in the correct spot to the remaining list
                remaining[(answer[i] as u8 - b'a') as usize] += 1;
            }
        }

        // Do 2nd pass to check incorrect spots or not in word
        for i in 0..5 {
            if result[i] != Some(WordleLetterResult::CorrectSpot) {
                let index = (guess[i] as u8 - b'a') as usize;
                // If number of remaining occurences of the letter in the word > 0
                if remaining[index] > 0 {
                    result[i] = Some(WordleLetterResult::IncorrectSpot);
                    remaining[index] -= 1;
                }
            }
        }

        // Save results
        for i in 0..self.results.len() {
            // First item without anything so populate results
            if self.results[i][0].is_none() {
                // For each result index
                for j in 0..self.results[i].len() {
                    // Add new results
                    self.results[i][j] = result[j];
                }
                break;
            }
        }

        self.guesses += 1;

        result
    }
}

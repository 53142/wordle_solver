use bevy::ecs::resource::Resource;

use crate::{
    models::{WORD_GUESSES, WORD_LENGTH, WordleLetterResult},
    wordle_words::WORDLE_WORDS,
};

// Stores the different constraints on the word
pub struct WordConstraints {
    // Stores the chars that must be in each individual position in the word to have a valid answer
    correct_positions: [Option<char>; WORD_LENGTH],
    // Stores the chars that aren't allowed to be in each individual position in the word to have a valid answer
    // If bool is true, the letter can't be in that position
    invalid_positions: [[bool; 26]; WORD_LENGTH],
    // The min number of each letter that must be in the word, includes green and yellow
    min_letter_counts: [u8; 26],
    // The max number of each letter that must be in the word, determined if there are repeated letters and one is gray
    max_letter_counts: [u8; 26],
}

impl WordConstraints {
    // Returns whether the given word would be a valid answer, given the known answer constraints
    fn matches(&self, word: &str) -> bool {
        let word: Vec<char> = word.chars().collect();
        // Count the number of occurrences of each letter in the word to compare with the min and max occurrence constraints
        let mut letter_count = [0u8; 26];

        // Check each letter in the word
        for i in 0..WORD_LENGTH {
            let letter = word[i];

            // Check correct positions
            if let Some(c) = self.correct_positions[i] {
                // Doesn't match required letter
                if c != letter {
                    return false;
                }
            }

            // Check invalid positions
            let letter_index = (letter as u8 - b'a') as usize;
            // If current word index can't have the current letter, word isn't valid
            if self.invalid_positions[i][letter_index] {
                return false;
            }

            // Add letter to the count
            letter_count[letter_index] += 1;
        }

        // Validate min and max letter counts
        for i in 0..letter_count.len() {
            // If too few or too many of each specific letter in the word, it is invalid
            if letter_count[i] < self.min_letter_counts[i]
                || letter_count[i] > self.max_letter_counts[i]
            {
                return false;
            }
        }

        true
    }
}

// Stores the information for each guessed word
#[derive(Clone, Copy)]
pub struct Guess {
    letters: [char; WORD_LENGTH],
    results: [WordleLetterResult; WORD_LENGTH],
}

impl Guess {
    pub fn new(letters: [char; WORD_LENGTH], results: [WordleLetterResult; WORD_LENGTH]) -> Self {
        Self {
            // Ensure all the letters are lowercase
            letters: letters.map(|l| l.to_ascii_lowercase()),
            results,
        }
    }
}

#[derive(Resource)]
pub struct WordleSolver {
    // Stores the guess or None if that guess hasn't been done yet
    guesses: [Option<Guess>; WORD_GUESSES],
    constraints: WordConstraints,
}

impl WordleSolver {
    pub fn new() -> Self {
        WordleSolver {
            guesses: [None; WORD_GUESSES],
            constraints: WordConstraints {
                correct_positions: [None; WORD_LENGTH],
                invalid_positions: [[false; 26]; WORD_LENGTH],
                min_letter_counts: [0u8; 26],
                max_letter_counts: [WORD_LENGTH as u8; 26],
            },
        }
    }

    // Generates and updates the constraints for the actual answer word given all of the existing words
    fn update_constraints(&mut self) -> Result<(), &'static str> {
        let mut new_constraints = WordConstraints {
            correct_positions: [None; WORD_LENGTH],
            invalid_positions: [[false; 26]; WORD_LENGTH],
            min_letter_counts: [0u8; 26],
            max_letter_counts: [WORD_LENGTH as u8; 26],
        };

        // Process each stored guess & associated result
        for guess in self.guesses.iter().flatten() {
            // Number of green and yellow letters
            let mut guess_letter_counts = [0u8; 26];

            // Which letter had at least one gray letter occurence in a guess
            let mut has_gray_letter = [false; 26];

            // For each letter in guess
            for i in 0..WORD_LENGTH {
                let letter = guess.letters[i];
                let letter_index = (letter as u8 - b'a') as usize;

                match guess.results[i] {
                    // Current letter is in the correct spot (green)
                    WordleLetterResult::CorrectSpot => {
                        match new_constraints.correct_positions[i] {
                            Some(prev_letter) if prev_letter != letter => {
                                return Err(
                                    "Green position letters are conflicting. Ensure data was accurately entered.",
                                );
                            }
                            _ => {
                                new_constraints.correct_positions[i] = Some(letter);
                            }
                        }

                        // Count occurrence
                        guess_letter_counts[letter_index] += 1;
                    }
                    WordleLetterResult::IncorrectSpot => {
                        // The letter can't be in this pos
                        new_constraints.invalid_positions[i][letter_index] = true;

                        // Count occurrence
                        guess_letter_counts[letter_index] += 1;
                    }
                    WordleLetterResult::NotInWord => {
                        // The letter can't be in this pos
                        // The letter being gray doesn't necessarily mean that it isn't in the word at all
                        // Since there can be multiple other letters
                        new_constraints.invalid_positions[i][letter_index] = true;

                        // Remember that this letter was gray for post-processing
                        has_gray_letter[letter_index] = true;
                    }
                }
            }

            // Update min & max counts
            for i in 0..26 {
                // Keep highest min letter occurrences count across guesses to narrow the range as much as possible
                new_constraints.min_letter_counts[i] =
                    new_constraints.min_letter_counts[i].max(guess_letter_counts[i]);

                // If has a gray letter, answer must be exactly num of non-gray occurrences of that letter
                if has_gray_letter[i] {
                    new_constraints.max_letter_counts[i] =
                        new_constraints.max_letter_counts[i].min(guess_letter_counts[i]);
                }
            }
        }
        self.constraints = new_constraints;
        Ok(())
    }

    // Add a new guess and its result
    pub fn add_guess(&mut self, guess: Guess) -> Result<(), &'static str> {
        // Get index for guess or throw error if ran out of guesses
        let Some(index) = self.guesses.iter().position(|guess| guess.is_none()) else {
            return Err("You reached the max number of guesses!");
        };

        // Store guess
        self.guesses[index] = Some(guess);

        // Reevaluate constraints with new guess
        if let Err(error) = self.update_constraints() {
            // Remove guess bc constraints invalid so the guess was likely typed wrong
            self.guesses[index] = None;

            return Err(error);
        }

        Ok(())
    }

    pub fn get_optimal_wordle_word(&self) -> Option<&str> {
        // If guessing the first word, return a known optimal word
        // There is no need to process any further rn
        if self.guesses[0].is_none() {
            return Some("salet");
        }

        // Find the first word that satisfies answer contraints or return None
        WORDLE_WORDS
            .trim()
            .lines()
            .find(|word| self.constraints.matches(word))
    }

    // TODO: Maybe display the results for each word as well?
    pub fn get_guesses(&self) -> String {
        let mut result = String::new();
        for guess in self.guesses.iter().flatten() {
            // Add array elements to the result string
            result.extend(guess.letters);
            result.push('\n');
        }

        result
    }
}

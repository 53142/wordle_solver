use crate::{models::WordleLetterResult, wordle_words::WORDLE_WORDS};

// Stores the different constraints on the word
pub struct WordConstraints {
    // Stores the chars that must be in each individual position in the word to have a valid answer
    correct_positions: [Option<char>; 5],
    // Stores the chars that aren't allowed to be in each individual position in the word to have a valid answer
    // If bool is true, the letter can't be in that position
    invalid_positions: [[bool; 26]; 5],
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
        for i in 0..5 {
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
    letters: [char; 5],
    results: [WordleLetterResult; 5],
}

pub struct WordleSolver {
    // Stores the guess or None if that guess hasn't been done yet
    guesses: [Option<Guess>; 6],
    constraints: WordConstraints,
}

impl WordleSolver {
    pub fn new() -> Self {
        WordleSolver {
            guesses: [None; 6],
            constraints: WordConstraints {
                correct_positions: [None; 5],
                invalid_positions: [[false; 26]; 5],
                min_letter_counts: [0u8; 26],
                max_letter_counts: [u8::MAX; 26],
            },
        }
    }

    // TODO: Make return a result instead of panicking
    // Generates and updates the constraints for the actual answer word given all of the existing words
    fn update_constraints(&mut self) {
        let mut new_constraints = WordConstraints {
            correct_positions: [None; 5],
            invalid_positions: [[false; 26]; 5],
            min_letter_counts: [0u8; 26],
            max_letter_counts: [u8::MAX; 26],
        };

        for guess in self.guesses {
            if guess.is_none() {
                break;
            }
            let guess = guess.unwrap();

            // Iterate through each letters in guess, recalulating the constraints for the new word
            for letter_index in 0..5 {
                match guess.results[letter_index] {
                    WordleLetterResult::CorrectSpot => {
                        // green
                        // If correct spot was previously defined to be something else, one of the results was likely inputted incorrectly
                        // So, throw an error
                        if new_constraints.correct_positions[letter_index].is_some() {
                            panic!("Conflicting word constraints!")
                        }
                        new_constraints.correct_positions[letter_index] =
                            Some(guess.letters[letter_index]);

                        // Increment min letter count
                        new_constraints.min_letter_counts
                            [(guess.letters[letter_index] as u8 - b'a') as usize] += 1;
                    }
                    WordleLetterResult::IncorrectSpot => {
                        // yellow
                        // Record forbidden position
                        new_constraints.invalid_positions[letter_index]
                            [(guess.letters[letter_index] as u8 - b'a') as usize] = true;

                        // Increment min letter count
                        new_constraints.min_letter_counts
                            [(guess.letters[letter_index] as u8 - b'a') as usize] += 1;
                    }
                    WordleLetterResult::NotInWord => {
                        // gray
                        // Record forbidden position
                        new_constraints.invalid_positions[letter_index]
                            [(guess.letters[letter_index] as u8 - b'a') as usize] = true;

                        // Update max letter count
                        // Having one char not in the word (appear gray) tells you exactly how many chars of that type must be in the word
                        // Bc it will only be gray if there are no more occurences of that char
                        // The max=min bc there must be exactly that many of those chars in the word
                        new_constraints.max_letter_counts
                            [(guess.letters[letter_index] as u8 - b'a') as usize] = new_constraints
                            .min_letter_counts
                            [(guess.letters[letter_index] as u8 - b'a') as usize]
                    }
                }
            }
        }

        // Combine new constraints with existing constraints

        // First deal with correct positions
        // If there are more correct positions previously defined, add them
        for (i, letter) in self.constraints.correct_positions.iter().enumerate() {
            if letter.is_some() && new_constraints.correct_positions[i].is_none() {
                new_constraints.correct_positions[i] = *letter
            }
        }

        // Then deal with invalid positions
        // If there are more invalid positions previously defined, add them as well
        for (i, letters) in self.constraints.invalid_positions.iter().enumerate() {
            for (j, letter) in letters.iter().enumerate() {
                // If letter previously defined as invalid for this spot, update new_constraints to match
                if *letter && !new_constraints.invalid_positions[i][j] {
                    new_constraints.invalid_positions[i][j] = true;
                }
            }
        }

        // Then deal with min letter counts
        // We want to keep the highest min letter count to narrow the range as much as possible
        for i in 0..self.constraints.min_letter_counts.len() {
            new_constraints.min_letter_counts[i] =
                new_constraints.min_letter_counts[i].max(self.constraints.min_letter_counts[i])
        }

        // Then deal with max letter counts
        // We want to keep the lowest max letter count to narrow the range as much as possible
        for i in 0..self.constraints.max_letter_counts.len() {
            new_constraints.max_letter_counts[i] =
                new_constraints.max_letter_counts[i].min(self.constraints.max_letter_counts[i])
        }

        self.constraints = new_constraints;
    }

    // Add a new guess and its result
    pub fn add_guess(&mut self, guess: Guess) -> Result<(), ()> {
        for i in 0..self.guesses.len() {
            if self.guesses[i].is_none() {
                self.guesses[i] = Some(guess);

                // Ensure that the constraints are up-to-date to quickly determine if the potential wordle words are valid later
                self.update_constraints();

                return Ok(());
            }
        }
        Err(())
    }

    pub fn get_optimal_wordle_word(&self) -> &str {
        // If guessing the first word, return a known optimal word
        // There is no need to process any further rn
        if self.guesses[0].is_none() {
            return "salet";
        }

        let potential_words: Vec<&str> = WORDLE_WORDS
            .trim()
            .lines()
            .into_iter()
            .filter(|word| self.constraints.matches(word))
            .collect();

        // For now, just return a valid word
        // In the future this needs to return a word that narrows the range of possible words the most
        potential_words[0]
    }
}

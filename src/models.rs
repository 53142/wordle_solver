#[derive(Copy, Clone, Debug, PartialEq)]
pub enum WordleLetterResult {
    CorrectSpot,
    IncorrectSpot,
    NotInWord,
}

// Store the max length for the Wordle word
pub const WORD_LENGTH: usize = 5;

// Store the number of guesses for the Wordle word
pub const WORD_GUESSES: usize = 6;

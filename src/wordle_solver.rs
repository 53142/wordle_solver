use crate::{models::WordleLetterResult, wordle_words::WORDLE_WORDS};

struct WordleSolver {
  // Stores the guess along with the result of that guess
  guesses: [[(char, Option<WordleLetterResult>); 5]; 6],
}

impl WordleSolver {
  fn get_optimal_wordle_word(&self) -> &str {
    // If guessing first word, return a known optimal word
    if self.guesses[0][0].1.is_none() {
      return "salet"
    }

    let mut potential_words: Vec<&str> = WORDLE_WORDS
      .trim()
      .lines()
      .into_iter()
      .filter(| word | {
        self.is_possible_answer(word)
      })
      .collect();

    // For now, just return a valid word
    // In the future this needs to return a word that narrows the range of possible words the most
    potential_words[0]
  }

  // Returns if the word could be a possible answer to the wordle, given the existing results
  // Checks each previous result
  fn is_possible_answer(&self, word: &str) -> bool {
    // Stores the letters and the amount of letters that the answer should contain
    let mut letters_must_contain = [0u8; 26];
    let mut correct_spot_letters: [Option<char>; 5] = [None; 5];

    // Check each previous result
    for i in 0..6 {
      if self.guesses[i][0].1.is_none() {
        break;
      }

      // Check the letters in each previous result

      // Temporarily store the new letters than the word must contain to consolidate it later on
      let mut new_letters_must_contain = [0u8; 26];
      for j in 0..5 {
        let result_letter = self.guesses[i][j].0;
        let result_letter_state = self.guesses[i][j].1.expect("Stored result data was broken. Stored word results partially contained None objects.");

        match result_letter_state {
          WordleLetterResult::CorrectSpot => {
            correct_spot_letters[j] = Some(result_letter);
          }
          WordleLetterResult::IncorrectSpot => {
            let index = result_letter as u8 - b'a';
            new_letters_must_contain[index as usize] += 1;
          },
          _ => (),
        }
      }

      // See if new_letters_must_contain had more/different letters than letters_must_contain,
      // if so, consolidate the new letters into letters_must_contain
      for (i, new_letter_num) in new_letters_must_contain.iter().enumerate() {
        let old_letter_num = letters_must_contain[i];

        // If new letter has more occurences, update occurrences
        if *new_letter_num > old_letter_num {
          letters_must_contain[i] = *new_letter_num
        }
      }
    }
    
    // Check if new word works

    // Keeps track of the number of each letter in the new word to verify it with the required number of each letter to satisfy the known requirements
    let mut new_word_letters = [0u8; 26];

    for (i, letter) in word.chars().enumerate() {
      new_word_letters[(letter as u8 - b'a') as usize] += 1;

      // If correct spot letter is set for this index and it doesn't match the letter in the new word at the same index,
      // the new word isn't a possible answer
      if correct_spot_letters[i].is_some() && letter != correct_spot_letters[i].unwrap() {
        return false;
      }
    }

    // Check if nums for new_word_letters is < letters_must_contain
    // If so, the new word is not sufficient
    for (i, num) in new_word_letters.iter().enumerate() {
      if num < &letters_must_contain[i] {
        return false;
      }
    }
    true
  }
}
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum WordleLetterResult {
    CorrectSpot,
    IncorrectSpot,
    NotInWord,
}

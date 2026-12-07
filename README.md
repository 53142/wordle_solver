# Wordle Solver

## About
A simple Wordle solver application. The application consists of a Wordle Simulator, the Wordle Solver, and a UI created with Bevy.

### Simulator
The Wordle Simulator is the first part of the application. It simulates the Wordle game to provide a baseline for testing the Wordle Solver again.
It contains the full game logic including win/loss detection, detection for each of the letter feedbacks like Green, Yellow, or Gray, and the full ability to make multiple guesses.

### Solver
The main part of the program is the Wordle solver. As of right now, the solver itself is incredibly simplistic. It essentially determines all the possible constraints on the answer based on the results of the guesses made including things like where certain letters need to be, where they can't be, and the number of letters in the word. Then, it filters a list of possible Wordle words by these constraints and just picks one of these words as an answer. In the future this algorithm will maybe be improved to choose a guess that minimizes the set of possible answers as much as possible with the goal of solving the World in the fewest number of guesses possible.

### UI


## Running
This application can be run by compiling it with `cargo run` or opening the .exe file in the releases tab for windows machines.
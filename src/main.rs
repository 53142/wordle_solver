mod models;
mod wordle_simulator;
mod wordle_solver;
mod wordle_words;

use bevy::{
    ecs::system::command,
    input::keyboard::KeyCode::Backspace,
    input_focus::{
        AutoFocus, FocusCause, InputFocus,
        tab_navigation::{TabGroup, TabIndex, TabNavigationPlugin},
    },
    prelude::*,
    text::{EditableText, EditableTextSystems, Justify::Center, TextCursorStyle},
    ui_widgets::TextInput,
};

use crate::{
    models::WordleLetterResult,
    wordle_solver::{Guess, WordleSolver},
};

#[derive(Component)]
struct GuessInput;

#[derive(Component)]
struct FeedbackInput;

#[derive(Component)]
struct OutputText;

#[derive(Component)]
struct PreviousGuessesText;

// Used to identify the letter that the input is on
#[derive(Component)]
struct GuessLetterInput(usize);

// Used for storing prev text value to detect changes
#[derive(Component, Default)]
struct PreviousLetterValue(String);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(TabNavigationPlugin)
        .insert_resource(WordleSolver::new())
        .add_systems(Startup, setup)
        .add_systems(
            PostUpdate, submit_guess
                .after(EditableTextSystems),
        )
        .add_observer(process_text_edit)
        .run();
}

fn setup(mut commands: Commands) {
    // Create camera for the polayer to see UI
    commands.spawn(Camera2d);

    // Main UI container
    let root = commands
        .spawn(Node {
            // Take up full size
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(16),
            ..default()
        })
        .id();

    // Make title text
    let title = commands
        .spawn((
            Text::new("Wordle Solver"),
            TextFont {
                font_size: FontSize::Px(50.0),
                ..default()
            },
            TextColor(Color::WHITE),
        ))
        .id();

    // Make text for instructions
    let instructions = commands
        .spawn(Text::new("Enter the guess and the guess results:"))
        .id();

    // Inputs section

    let input_container = commands
        .spawn((
            Node {
                width: px(500),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(8),
                ..default()
            },
            TabGroup::new(0),
        ))
        .id();

    let guess_label = commands
        .spawn((
            Text::new("Guess"),
            TextFont {
                font_size: FontSize::Px(20.0),
                ..default()
            },
            TextColor(Color::WHITE),
        ))
        .id();

    let word_input_container = commands
        .spawn(Node {
            width: px(300),
            justify_content: JustifyContent::Center,
            flex_direction: FlexDirection::Row,
            column_gap: px(8),
            ..default()
        })
        .id();

    // Render each letter box
    let letter_inputs: Vec<Entity> = (0..5)
        .map(|i| spawn_letter_tile(&mut commands, i))
        .collect();

    // Feedback label
    let feedback_label = commands
        .spawn((
            Text::new("Letter Feedback (G,Y, or B):"),
            TextFont {
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(Color::WHITE),
        ))
        .id();

    // Feedback input
    let feedback_input = commands
        .spawn((
            Node {
                width: percent(100),
                border: px(2).all(),
                padding: px(8).all(),
                ..default()
            },
            BorderColor::all(Color::WHITE),
            BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
            TextInput,
            EditableText {
                visible_width: Some(5.0),
                allow_newlines: false,
                ..default()
            },
            TextLayout::no_wrap().with_justify(Center),
            TextFont {
                font_size: FontSize::Px(24.0),
                ..default()
            },
            TextCursorStyle {
                color: Color::WHITE,
                selection_color: Color::srgb(0.2, 0.4, 0.8),
                selected_text_color: Some(Color::WHITE),
                unfocused_selection_color: Color::NONE,
                ..default()
            },
            TabIndex(5),
            FeedbackInput,
        ))
        .id();

    // Next suggestion output
    let output = commands
        .spawn((
            Node {
                width: px(350),
                justify_content: JustifyContent::Center,
                padding: px(12).all(),
                ..default()
            },
            // Template text
            Text::new("Suggested Word: SALET"),
            TextLayout::justify(Justify::Center),
            TextFont {
                font_size: FontSize::Px(26.0),
                ..Default::default()
            },
            OutputText,
        ))
        .id();

    let prev_guesses_label = commands
        .spawn((
            Text::new("Previous Guesses:"),
            TextFont {
                font_size: FontSize::Px(14.0),
                ..default()
            },
            TextColor(Color::WHITE),
        ))
        .id();

    let prev_guesses = commands
        .spawn((
            Text::new(""),
            TextFont {
                font_size: FontSize::Px(12.0),
                ..default()
            },
            TextLayout::justify(Justify::Center),
            TextColor(Color::WHITE),
            PreviousGuessesText,
        ))
        .id();

    // Add letter inputs to the word input container
    commands
        .entity(word_input_container)
        .add_children(&letter_inputs);

    // Put input elements in the input container
    commands.entity(input_container).add_children(&[
        guess_label,
        word_input_container,
        feedback_label,
        feedback_input,
    ]);

    // Put everything in main container
    commands.entity(root).add_children(&[
        title,
        instructions,
        input_container,
        output,
        prev_guesses_label,
        prev_guesses,
    ]);
}

fn spawn_letter_tile(commands: &mut Commands, index: usize) -> Entity {
    // Outer tile
    let tile = commands
        .spawn((
            Node {
                width: px(48),
                height: px(48),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: px(2).all(),
                border_radius: BorderRadius::all(CornerRadius::circular(px(5.0))),
                ..default()
            },
            BorderColor::all(Color::srgb(0.35, 0.38, 0.42)),
            BackgroundColor(Color::srgb(0.12, 0.13, 0.15)),
        ))
        .id();

    // Inner input
    let input = commands
        .spawn((
            Node::default(),
            TextInput,
            EditableText {
                visible_width: Some(2.0),
                allow_newlines: false,
                max_characters: Some(1),
                ..default()
            },
            TextFont {
                font_size: FontSize::Px(30.0),
                ..default()
            },
            TextColor(Color::WHITE),
            TextCursorStyle {
                color: Color::WHITE,
                selection_color: Color::srgb(0.2, 0.4, 0.8),
                selected_text_color: Some(Color::WHITE),
                unfocused_selection_color: Color::NONE,
                ..default()
            },
            TextLayout::no_wrap(),
            TabIndex(index as i32),
            GuessLetterInput(index),
            PreviousLetterValue::default(),
        ))
        .id();

    // Autofocus the first element
    if index == 0 {
        commands.entity(input).insert(AutoFocus);
    }

    // Put the text input inside the visual tile.
    commands.entity(tile).add_child(input);

    tile
}

// Automatically advance the cursor to the next input box after a character was typed
fn process_text_edit(
    keyboard: Res<ButtonInput<KeyCode>>,
    // Get user input
    mut input_query: Query<(&EditableText, &GuessLetterInput, &mut PreviousLetterValue)>,
    all_letter_inputs: Query<(Entity, &GuessLetterInput)>,
    // used to change the focus to select the next input
    mut input_focus: ResMut<InputFocus>,
) {
    let Some(focused_entity) = input_focus.get() else {
        return;
    };

    let Ok((editable_text, letter_input, mut previous_value)) = input_query.get_mut(focused_entity)
    else {
        return;
    };

    let current_val = editable_text.value().to_string();

    // // Don't do anything if a key is currently being held down to prevent glitchy or unwanted behavior
    // if keyboard.get_pressed().next().is_some() {
    //     return;
    // }

    // Backspace when deleting letter or letter already deleted
    // Don't move back if there is a letter already in the box
    if keyboard.just_pressed(Backspace) && current_val.is_empty() {
        let prev_index = letter_input.0.saturating_sub(1);
        if let Some((next_entity, _)) = all_letter_inputs.iter().find(|(_, i)| i.0 == prev_index) {
            input_focus.set(next_entity, FocusCause::Navigated)
        };
        return;
    }

    // If nothing changed, there is nothing to do
    if current_val == previous_value.0 {
        return;
    }

    // Determine next letter input index
    let next_index = if current_val.is_empty() {
        // Current value changed to empty so the letter was deleted
        // Do a saturating sub to ensure don't underflow and try to get too small of an input
        letter_input.0.saturating_sub(1)
    } else {
        // Same for adding to ensure don't try to traverse to invalid location
        letter_input.0.saturating_add(1)
    };

    // Find the entity cooresponding to the appropriate index if can
    if let Some((next_entity, _)) = all_letter_inputs.iter().find(|(_, i)| i.0 == next_index) {
        input_focus.set(next_entity, FocusCause::Navigated)
    }

    previous_value.0 = current_val;
}

// Check if guess submitted and if so process guess with the internal wordle solver engine and return the result or an error message if issues with query
fn submit_guess(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut solver: ResMut<WordleSolver>,
    mut guess_inputs: Query<
        (
            &mut EditableText,
            &GuessLetterInput,
            &mut PreviousLetterValue,
        ),
        Without<FeedbackInput>,
    >,
    mut feedback_inputs: Query<&mut EditableText, (With<FeedbackInput>, Without<GuessInput>)>,
    mut output_query: Query<&mut Text, (With<OutputText>, Without<PreviousGuessesText>)>,
    mut prev_guesses_query: Query<&mut Text, (With<PreviousGuessesText>, Without<OutputText>)>,
) {
    // Guess not submitted so return
    if !keyboard.just_pressed(KeyCode::Enter) {
        return;
    }

    // Get the different input fields
    let Ok(mut feedback_input) = feedback_inputs.single_mut() else {
        return;
    };

    let Ok(mut output) = output_query.single_mut() else {
        return;
    };

    let Ok(mut prev_guesses) = prev_guesses_query.single_mut() else {
        return;
    };

    let mut guess_letters = [' '; 5];

    for (input, letter_input, _) in &mut guess_inputs {
        // Get user input
        let a = input.value().to_string();
        let b = a.trim();
        let mut chars = b.chars();

        let Some(letter) = chars.next() else {
            output.0 = "Enter all five letters.".to_string();
            return;
        };

        // Too many chars in word or there are multiple chars in each tile
        // Or skip if the char is not a letter
        if chars.next().is_some() || letter_input.0 >= 5 || !letter.is_alphabetic() {
            output.0 = "Invalid letter input".to_string();
            return;
        }

        // Add guess to array bc its prob valid
        guess_letters[letter_input.0] = letter.to_ascii_lowercase();
    }

    let feedback_text = feedback_input
        .value()
        .to_string()
        .trim()
        .to_ascii_uppercase();

    // If feedback is too long or not G, Y, or B, it is invalid
    if feedback_text.len() != 5
        || !feedback_text
            .bytes()
            .all(|b| matches!(b, b'G' | b'Y' | b'B'))
    {
        output.0 =
            "Feedback should be exactly 5 characters long and use only G, Y, or B!".to_string();
        return;
    }

    let mut results = [WordleLetterResult::NotInWord; 5];
    for (i, char) in feedback_text.bytes().enumerate() {
        results[i] = match char {
            b'G' => WordleLetterResult::CorrectSpot,
            b'Y' => WordleLetterResult::IncorrectSpot,
            b'B' => WordleLetterResult::NotInWord,
            _ => unreachable!(),
        };
    }

    let guess = Guess::new(guess_letters, results);

    solver.add_guess(guess).expect(
        "Unable to add word! Are you trying to enter too many words or is the input invalid?",
    );

    output.0 = format!(
        "Next word: {}",
        solver.get_optimal_wordle_word().unwrap_or("VERIFY INPUT!")
    );

    println!("Solver best option: {:?}", solver.get_optimal_wordle_word());

    prev_guesses.0 = solver.get_guesses();

    // Clear letter inputs & reset their prev values
    for (mut input, _, mut previous_value) in &mut guess_inputs {
        input.clear();
        previous_value.0.clear();
    }

    // Clear feedback input
    feedback_input.clear();
}
